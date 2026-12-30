//! A seat that comes back to its server's game inside a battle, or to another record than it left
//! (E24 M8 T8a, `docs/epics/E24-design-m8.md` §8.50 steps 3 and 4), through the view's session on
//! the loopback host: the client that kept its frames, one that kept nothing but the token, the view
//! opened again after a cut record and after a server's restart.

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_battle_client::live::Question;
use h3_contracts::PlayerId;
use h3_game::GameCommand as EngineCommand;
use h3_map_view::clock::Linked;
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{
    AdventureEvent, Answer, Decision, GameCommand, GameEvent, Pos as WirePos, SchoolChoice,
};

use super::{
    CASTLE, MapFile, PEASANTS, attack, attacked, fought_online, leveled, links, online_view,
    peasants, played_now, snapshots, waited_on,
};
use crate::hot_seat::tests::{hero, strike, walk};
use crate::play::{Kept, Viewed, view_begins, view_due};
use crate::remote::tests::faults::{Cut, recorded_pair, retaken, uploaded_bounded};
use crate::remote::tests::{
    Loopback, rules as host_rules, uploaded_alone, uploaded_asking, uploaded_pair,
};
use crate::remote::{Online, Remote, SILENCE};
use crate::window::before::close_open;
use crate::window::{Ended, KeptMessage, Session as _};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The seat's record is the server's, from its message `first` where one is named.
fn whole(online: &mut Online, first: Option<u32>) {
    let mut lines = Vec::new();
    crate::connect::checked(online, &mut lines).unwrap();
    let first = first.map_or_else(String::new, |n| format!("{n} to "));
    let told = format!("the seat's record: the server's, messages {first}");
    assert!(lines[0].starts_with(&told), "{lines:?}");
}

/// `player`'s battle commands in `host`'s journal.
fn struck(host: &Loopback, player: PlayerId) -> usize {
    let battle = |e: &GameEntry| matches!(e, GameEntry::Numbered(p, _, EngineCommand::Battle(_)) if *p == player);
    host.journal(1).iter().filter(|e| battle(e)).count()
}

/// `seat` served by `viewed` at `now` until its turn came, its question or its end.
fn ready(viewed: &mut Viewed<'_, Remote>, seat: &mut GameSeat, now: u64) {
    for _ in 0..2_000 {
        assert_eq!(viewed.serve(seat).unwrap(), Vec::<String>::new());
        assert!(!viewed.reopens());
        seat.poll(0).unwrap();
        if seat.over() || seat.turn().is_some() || seat.question().is_some() {
            return;
        }
        viewed.side_clock(now, true);
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the battle waits");
}

/// Its turn struck.
fn struck_once(seat: &mut GameSeat) {
    let command = strike(seat.turn().unwrap().0);
    seat.send(command).unwrap();
}

#[test]
fn a_server_s_view_dropped_in_its_battle_re_joins_and_fights_on() {
    // `--drop-battle 1`: Red's battle against monsters, dropped once its first command was answered:
    // the missed frames and the fresh snapshot to the battle's seat, its targets asked again, the
    // battle won, the turn runs on; the record the server's, one snapshot more in it.
    let map = peasants("[[13, 20]]", 1_000);
    let file = MapFile::with("rejoin-own", &map, &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("rejoin-own", &file.0, None);
    online.host_mut().plan_battle_drop(Some(1));
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, RED);
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(viewed.walk(1_000, ours, vec![north]).unwrap(), None);
    // Not outside a battle, nor before a command of its own.
    assert_eq!(viewed.dropped(1_000).unwrap(), Vec::<String>::new());
    let mut seat = viewed.shown_battle(1_000).unwrap();
    ready(&mut viewed, &mut seat, 1_000);
    assert_eq!(viewed.notes(), Vec::<String>::new());
    fought_online(&mut viewed, &mut seat, 1_000);
    let lines = viewed.notes();
    assert_eq!(lines[0], "day 1: dropped the connection", "{lines:?}");
    assert!(
        lines[4].starts_with("re-joined after message "),
        "{lines:?}"
    );
    // A planned drop is not told the player.
    assert_eq!(links(&mut viewed), []);
    assert!(seat.over() && viewed.returned(2_000).unwrap());
    let commands = struck(&host, RED);
    let accepted = seat.record().unwrap().commands().count();
    assert!(
        commands > 1 && commands <= accepted,
        "{commands} {accepted}"
    );
    assert_eq!(snapshots(&online, RED), 2);
    whole(&mut online, Some(1));
}

#[test]
fn a_waiting_defender_dropped_in_its_battle_re_joins_and_fights_on() {
    // The computer's attack on the waiting seat, the drop at the defender's side's turn, the attack
    // going on meanwhile; the view waits on to its next turn after it.
    let file = MapFile::with(
        "rejoin-defends",
        &attack("[[0, 180]]", "[[12, 5]]"),
        &[CASTLE],
    );
    let (mut online, _host) = uploaded_alone("rejoin-defends", &file.0);
    online.host_mut().plan_battle_drop(Some(1));
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    let defended = attacked(&mut viewed, 1_000);
    let mut seat = viewed.shown_battle(2_000).unwrap();
    fought_online(&mut viewed, &mut seat, 2_000);
    let lines = viewed.notes();
    assert_eq!(lines[0], "day 1: dropped the connection", "{lines:?}");
    assert!(!viewed.returned(3_000).unwrap());
    // The attack's end laid on its walk, as without the drop.
    let played = played_now(&viewed);
    let ended = (played.defended.iter()).find(|d| d.started == defended.started);
    assert_eq!(ended.unwrap().winner, Some(0));
    waited_on(&mut viewed, 4_000);
    whole(&mut online, Some(1));
}

#[test]
fn a_side_away_from_two_humans_battle_takes_up_what_it_missed() {
    // Blue's connection cut while Red's side acts: Red's commands meanwhile are in the missed frames,
    // Blue's turn after them. Blue's next away sees the battle's end: its seat reaches its result.
    let map = attack("[[12, 2]]", "[[0, 20]]");
    let file = MapFile::with("rejoin-duel", &map, &[CASTLE]);
    let (mut online, blue, host) = uploaded_pair("rejoin-duel", &file.0, None);
    let mut blue = blue.seated();
    assert!(view_due(&mut blue, BLUE).unwrap().is_none());
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, RED);
    let (mut kept_red, mut kept_blue) = (Kept::default(), Kept::default());
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept_red);
    let mut defender = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
    assert!(red.tick(1_000).unwrap());
    let path = (1..=3).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(red.walk(1_000, ours, path).unwrap(), None);
    let mut red_seat = red.shown_battle(1_000).unwrap();
    for _ in 0..1_000 {
        assert_ne!(defender.waited(1_000).unwrap(), Ended::Again);
        if defender.hot.fighting() == Some(BLUE) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut blue_seat = defender.shown_battle(1_000).unwrap();
    // Red's side acts, Blue away: down until Red's command is played.
    let away = |on: bool| {
        host.faults(|f| f.deaf = on);
        if on {
            host.cut(*host.seats().last().unwrap());
        }
    };
    let mut told = Vec::new();
    for round in 0..2_000 {
        ready(&mut red, &mut red_seat, 1_000);
        if red_seat.over() {
            break;
        }
        let blind = round % 2 == 0;
        if blind {
            away(true);
            for _ in 0..600 {
                defender.serve(&mut blue_seat).unwrap();
                if defender.hot.down() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(defender.hot.down());
        }
        struck_once(&mut red_seat);
        assert_eq!(red.serve(&mut red_seat).unwrap(), Vec::<String>::new());
        if blind {
            away(false);
        }
        // Blue's turn, or Red's again, or the end.
        for _ in 0..2_000 {
            red.serve(&mut red_seat).unwrap();
            red_seat.poll(0).unwrap();
            defender.serve(&mut blue_seat).unwrap();
            blue_seat.poll(0).unwrap();
            told.extend(links(&mut defender));
            if !defender.hot.down() && blue_seat.turn().is_some() {
                struck_once(&mut blue_seat);
            }
            if red_seat.turn().is_some() || red_seat.over() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    assert!(red_seat.over());
    for _ in 0..600 {
        defender.serve(&mut blue_seat).unwrap();
        blue_seat.poll(0).unwrap();
        if blue_seat.over() && !defender.hot.down() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(blue_seat.over());
    assert!(told.starts_with(&[Linked::Lost, Linked::Back]), "{told:?}");
    assert!(red.returned(2_000).unwrap());
    assert!(!defender.returned(2_000).unwrap());
    assert_eq!(red.end_turn(3_000).unwrap(), Ended::Waits);
    waited_on(&mut defender, 3_000);
    drop((red, defender));
    whole(&mut online, Some(1));
    whole(&mut blue, Some(1));
}

/// The view of `online` opened as play opens one the game holds a battle for: fought first through
/// the view's session, then where the next is set up from.
fn fought_first(online: &mut Online) {
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    assert!(view_due(online, RED).unwrap().is_none());
    view_begins(online, RED);
    let mut kept = Kept::default();
    let mut viewed = online_view(online, (&map, &rules), (RED, 0), &mut kept);
    let (battle, hidden) = viewed.open_battle().unwrap();
    assert!(!hidden);
    let mut seat = viewed.battle(1_000, battle).unwrap();
    assert!(!seat.over());
    fought_online(&mut viewed, &mut seat, 1_000);
    assert!(viewed.returned(2_000).unwrap());
    assert_eq!(viewed.open_battle(), None);
}

/// The next view of `online` from where the seat stands: opened, its walk's turn ended.
fn opened(online: &mut Online) {
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    assert!(view_due(online, RED).unwrap().is_none());
    view_begins(online, RED);
    let mut kept = Kept::default();
    let left = online.leave(RED);
    let mut viewed = online_view(online, (&map, &rules), (RED, 0), &mut kept);
    // The winner's level-up, its player's to answer (its box is `super::opened`'s).
    let level = matches!(viewed.decision(), Some(Decision::LevelUp { .. }));
    let mut lines = Vec::new();
    assert!(!close_open(&mut viewed, 3_000, &mut lines).unwrap());
    assert!(lines.is_empty());
    leveled(&mut viewed, 3_000);
    assert_eq!(viewed.decision(), None);
    viewed.from = if level { viewed.hot.leave(RED) } else { left };
    // Nothing of what came before lies in it.
    let played = played_now(&viewed);
    assert!(played.visits.is_empty() && played.defended.is_empty());
    assert!(viewed.tick(4_000).unwrap());
    assert_eq!(viewed.end_turn(4_000).unwrap(), Ended::Waits);
}

#[test]
fn a_fresh_client_takes_up_its_battle_before_its_view() {
    // The client that kept nothing but its token: its record tells the battle from its start; the
    // battle first, then the view from after it.
    let map = peasants("[[13, 20]]", 1_000);
    let file = MapFile::with("rejoin-fresh", &map, &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("rejoin-fresh", &file.0, None);
    let (ours, at) = hero(&online, RED);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
    let mut seat = online.battle().unwrap();
    for _ in 0..2_000 {
        assert!(online.serve(&mut seat).unwrap().is_empty());
        seat.poll(0).unwrap();
        if seat.turn().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    struck_once(&mut seat);
    assert!(online.serve(&mut seat).unwrap().is_empty());
    assert_eq!(struck(&host, RED), 1);
    let mut online = retaken(online);
    fought_first(&mut online);
    assert!(struck(&host, RED) > 1);
    opened(&mut online);
    whole(&mut online, Some(1));
    // A client that takes it up after the battle holds none.
    let online = retaken(online);
    assert_eq!(online.fighting(), None);
}

#[test]
fn a_fresh_client_whose_record_was_cut_past_its_battle_s_start_fights_it_on() {
    // The server's record bounded: what is left of it begins at a snapshot that holds the battle.
    let map = peasants("[[13, 20]]", 1_000);
    let file = MapFile::with("rejoin-cut", &map, &[PEASANTS]);
    let mut online = uploaded_bounded("rejoin-cut", &file.0, 1);
    let (ours, at) = hero(&online, RED);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
    assert!(online.fights_on(RED));
    // Its own record whole, the server's cut at each snapshot.
    assert_eq!(online.first(RED), Some(1));
    let mut online = retaken(online);
    assert!(online.first(RED) > Some(1));
    assert!(online.fights_on(RED) && !online.unseen(RED));
    fought_first(&mut online);
    opened(&mut online);
    whole(&mut online, None);
}

#[test]
fn auto_combat_s_open_question_is_asked_again_after_a_re_join() {
    // The question open at the drop: the client that kept its seat goes on showing it, one that kept
    // nothing is asked it; one whose question was lost with the connection is asked it once it is
    // back. Its Cancel fights on.
    let file = MapFile::with("rejoin-asked", &peasants("[[0, 1]]", 50), &[PEASANTS]);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    for case in ["kept", "fresh", "lost"] {
        let (mut online, _blue, host) = uploaded_asking("rejoin-asked", &file.0);
        let (ours, at) = hero(&online, RED);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let mut seat = viewed.shown_battle(1_000).unwrap();
        ready(&mut viewed, &mut seat, 1_000);
        let red = host.seats()[0];
        if case == "lost" {
            let host_ref = viewed.hot.host();
            host_ref.times(SILENCE, Duration::from_millis(50));
            host.faults(|f| (f.trap, f.deaf) = (Some((red, Cut::After)), true));
        }
        seat.auto(true).unwrap();
        viewed.serve(&mut seat).unwrap();
        assert_eq!(seat.question().is_some(), case != "lost", "{case}");
        host.faults(|f| f.deaf = false);
        if case == "kept" {
            host.cut(red);
            for _ in 0..600 {
                viewed.serve(&mut seat).unwrap();
                if links(&mut viewed).contains(&Linked::Back) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(viewed.serve(&mut seat).unwrap(), Vec::<String>::new());
        }
        if case == "fresh" {
            online = retaken(online);
            viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
            seat = viewed.shown_battle(1_000).unwrap();
        } else {
            ready(&mut viewed, &mut seat, 1_000);
        }
        assert_eq!(seat.question(), Some(Question::Retreat), "{case}");
        seat.reply(false).unwrap();
        fought_online(&mut viewed, &mut seat, 1_000);
        assert!(seat.over(), "{case}");
        viewed.returned(2_000).unwrap();
        let record = online.record(RED).unwrap();
        assert!(!record.contains("GameRejected"), "{case}");
        whole(&mut online, Some(1));
    }
}

#[test]
fn a_server_s_view_whose_record_was_cut_opens_again() {
    // Blue's view waits, its connection away; Red's long turn passes the bound of Blue's record: the
    // re-join begins it at a snapshot past a gap. The view lays nothing more out, whatever is open
    // over it closes, it is left as it stands, and the next is set up from there: it waits on through
    // Red's turn to its own.
    let (mut online, blue, host) = recorded_pair("rejoin-anew", 4 << 10);
    let mut blue = blue.seated();
    assert!(view_due(&mut blue, BLUE).unwrap().is_none());
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept);
    assert!(viewed.waits() && viewed.tick(1_000).unwrap());
    host.faults(|f| f.deaf = true);
    host.cut(*host.seats().last().unwrap());
    for k in 0..60 {
        assert_eq!(online.quick_combat(k % 2 == 0), Ok((1, None)));
    }
    host.faults(|f| f.deaf = false);
    for _ in 0..600 {
        assert!(viewed.tick(1_100).unwrap());
        if viewed.reopens() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(viewed.reopens());
    assert_eq!(viewed.waited(1_200).unwrap(), Ended::Waits);
    assert_eq!(viewed.kept(1_200).unwrap(), Some(KeptMessage::Anew));
    let refused = viewed.manage(1_200, GameCommand::EndTurn {}).unwrap();
    assert_eq!(refused.as_deref(), Some("the view opens again"));
    let why = viewed.anew().unwrap();
    assert_eq!(why, "the server cut the seat's record while it was away");
    assert!(!viewed.reopens());
    viewed.leave();
    let left = viewed.left.take().unwrap();
    let mut viewed = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept);
    viewed.from = Some(left);
    let (record, _) = viewed.record().unwrap();
    assert_eq!(record.messages.len(), 1);
    played_now(&viewed);
    assert!(viewed.waits());
    assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    waited_on(&mut viewed, 2_000);
    assert!(played_now(&viewed).waits);
    assert_eq!(viewed.end_turn(2_100).unwrap(), Ended::Waits);
    whole(&mut blue, None);
}

#[test]
fn a_server_restarted_inside_a_battle_has_it_fought_on() {
    // The server restarts inside Red's battle: the game is told afresh, the battle's seat of none of
    // its battles: the battle is left, the view too, and the battle fought on before the next view.
    // No command is played twice. The headless seat's the same.
    let map = peasants("[[13, 20]]", 1_000);
    let file = MapFile::with("rejoin-restart", &map, &[PEASANTS]);
    for headless in [false, true] {
        let (mut online, _blue, host) = uploaded_pair("rejoin-restart", &file.0, None);
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let (ours, at) = hero(&online, RED);
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(viewed.walk(1_000, ours, vec![north]).unwrap(), None);
        let mut seat = viewed.shown_battle(1_000).unwrap();
        ready(&mut viewed, &mut seat, 1_000);
        struck_once(&mut seat);
        ready(&mut viewed, &mut seat, 1_000);
        assert_eq!(struck(&host, RED), 1);
        host.restart(1);
        if headless {
            let mut run = crate::script::Run::start(&online);
            // Its own seat of the battle, made before the restart was read.
            run.fight(&mut online, RED).unwrap();
            assert_eq!(run.played().battles, 1);
        } else {
            for _ in 0..600 {
                viewed.serve(&mut seat).unwrap();
                if viewed.reopens() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            let why = viewed.anew().unwrap();
            assert_eq!(why, "the server restarted and told the game afresh");
            fought_first(&mut online);
        }
        // Every command of Red's battle in the record, once.
        let text = online.record(RED).unwrap();
        let battles = h3_view::game_record::parse(&text).unwrap().battles();
        assert_eq!(battles.len(), 1);
        assert!(struck(&host, RED) > 1);
        opened(&mut online);
        whole(&mut online, Some(1));
    }
}

#[test]
fn a_decision_open_as_a_view_opens_is_the_player_s() {
    // Red's hero in a School of War, its choice open, then a client that kept nothing: the view asks
    // it at its start (`super::opened`), so it is left open; every walk and End Turn is refused
    // until its player answers it.
    let war = "AVSwar20.def 100111110000111110011111111111111111111111111111 \
        010000000000000000000000000000000000000000000000 111111111 011111111 107 0 0 0";
    let map = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5], class = 2 }, { at = [32, 32], owner = 1 }]\n\
         view = [0, 0, 0]\nobjects = [{ def = \"AVSwar20.def\", at = [6, 4] }]\n";
    let file = MapFile::with("rejoin-school", map, &[war]);
    let (mut online, _blue, _host) = uploaded_pair("rejoin-school", &file.0, None);
    let (ours, at) = hero(&online, RED);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
    assert!(online.decision(RED).is_some());
    let mut online = retaken(online);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    let mut lines = Vec::new();
    // Nor where another player's turn runs as the view opens (E24 M7's review, item 3).
    for waits in [true, false] {
        viewed.waits = waits;
        assert!(!close_open(&mut viewed, 1_000, &mut lines).unwrap());
    }
    assert!(lines.is_empty() && viewed.decision().is_some());
    let refused = viewed.end_turn(1_050).unwrap();
    assert!(matches!(refused, Ended::Refused(_)), "{refused:?}");
    let leave = Answer::School {
        choice: SchoolChoice::Leave,
    };
    assert_eq!(viewed.answer(1_050, leave).unwrap(), None);
    assert_eq!(viewed.decision(), None);
    assert_eq!(viewed.end_turn(1_100).unwrap(), Ended::Waits);
    whole(&mut online, Some(1));
}

/// The first view of `online`'s seat `player` as play opens it: its record's start and its turns.
fn first_view(online: &mut Online, player: PlayerId) -> (bool, h3_map_view::engine::Played) {
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    assert!(view_due(online, player).unwrap().is_none());
    let opening = online.opening(player);
    let from = (!opening).then(|| online.leave(player).unwrap());
    view_begins(online, player);
    let stands = online.seat(player).unwrap().view.clone().unwrap();
    let mut kept = Kept::default();
    let mut viewed = online_view(online, (&map, &rules), (player, player.raw()), &mut kept);
    viewed.from = from;
    let (record, _) = viewed.record().unwrap();
    let ServerMessage::GameSnapshot { observation, .. } = &record.messages[0] else {
        panic!("no snapshot at its start");
    };
    if opening {
        assert_eq!(record.header.first, 1);
        assert_eq!(
            record.messages,
            viewed.hot.since(player, None).unwrap().0.messages
        );
    } else {
        // Where the seat stands, and nothing of its past after it.
        assert_eq!(*observation, stands);
        assert_eq!(record.messages.len(), 1);
    }
    (opening, played_now(&viewed))
}

#[test]
fn a_seat_taken_again_by_its_token_opens_where_the_game_stands() {
    // A client closed on day 2 and started again with its seat's token alone (`shell --online`,
    // `connect --window --token`): its first view shows day 2, in its own turn and waiting through
    // another's, never the game's start with what happened since after it. A seat in its game's
    // opening keeps its record whole: the first turns, the day's events.
    let file = MapFile::with("rejoin-token", &peasants("[[13, 20]]", 1), &[PEASANTS]);
    let (mut red, blue, _host) = uploaded_pair("rejoin-token", &file.0, None);
    let mut blue = blue.seated();
    assert!(first_view(&mut red, RED).0);
    assert!(
        first_view(&mut blue, BLUE).0,
        "waiting through Red's first turn"
    );
    // Red walked: taken again on day 1 it does not walk again; Blue has done nothing yet.
    let (ours, at) = hero(&red, RED);
    let south = WirePos { y: at.y + 1, ..at };
    assert_eq!(red.play(RED, walk(ours, vec![south])).unwrap(), None);
    let mut red = retaken(red);
    let (opening, played) = first_view(&mut red, RED);
    assert!(!opening && !played.waits);
    assert_eq!(hero(&red, RED).1, south);
    assert_eq!(red.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    // Blue's own first turn: still its opening, the day's events not seen yet.
    waits_for(&mut blue, BLUE);
    assert!(first_view(&mut blue, BLUE).0);
    // Red's first turn over, no longer an opening, whoever takes it.
    let mut red = retaken(red);
    let (opening, played) = first_view(&mut red, RED);
    assert!(!opening && played.waits);
    assert_eq!(blue.play(BLUE, GameCommand::EndTurn {}).unwrap(), None);
    // Day 2: Red's turn, Blue waiting.
    waits_for(&mut red, RED);
    for (seat, player, waits) in [(red, RED, false), (blue, BLUE, true)] {
        let mut seat = retaken(seat);
        let (opening, played) = first_view(&mut seat, player);
        assert!(!opening);
        assert_eq!(played.waits, waits, "{player:?}");
        assert_eq!(seat.seat(player).unwrap().view.as_ref().unwrap().day, 2);
        whole(&mut seat, Some(1));
    }
}

#[test]
fn a_seat_taken_again_after_a_restart_on_day_1_opens_where_the_game_stands() {
    // E24 L8b, the review's R-l8b-3: a restarted server tells its last round into the records again
    // without who gave a command (`GameSession::reopened_told`). A client that has its token alone
    // still sees that its own turn has begun: its walk is not played to it a second time.
    let near = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5] }, { at = [8, 7], owner = 1 }]\nview = [0, 0, 0]\n";
    let file = MapFile::new("rejoin-restart-day-1", near);
    let (mut red, blue, host) = uploaded_pair("rejoin-restart-day-1", &file.0, None);
    let (ours, at) = hero(&red, RED);
    let south = WirePos { y: at.y + 1, ..at };
    assert_eq!(red.play(RED, walk(ours, vec![south])).unwrap(), None);
    let mut blue = blue.seated();
    host.restart(1);
    let mut red = retaken(red);
    let (opening, played) = first_view(&mut red, RED);
    assert!(!opening && !played.waits);
    assert_eq!(hero(&red, RED).1, south);
    // Blue did nothing yet: its first turn is before it, Red's walk in it.
    blue = retaken(blue);
    assert!(first_view(&mut blue, BLUE).0);
    whole(&mut red, Some(1));
    whole(&mut blue, Some(1));
}

#[test]
fn a_seat_taken_again_in_another_s_turn_is_shown_the_whole_of_it() {
    // The review's R-l8b-2: Blue comes back inside Red's second turn, so its view was told the rest
    // of it alone; as its own turn runs its host still has Red's whole turn (Replay Opponent Turn).
    let near = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5] }, { at = [8, 7], owner = 1 }]\nview = [0, 0, 0]\n";
    let file = MapFile::new("rejoin-inside", near);
    let (mut red, blue, _host) = uploaded_pair("rejoin-inside", &file.0, None);
    let mut blue = blue.seated();
    assert_eq!(red.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    waits_for(&mut blue, BLUE);
    assert_eq!(blue.play(BLUE, GameCommand::EndTurn {}).unwrap(), None);
    waits_for(&mut red, RED);
    let (ours, at) = hero(&red, RED);
    let step = |x: u16| {
        let to = WirePos { x: at.x + x, ..at };
        walk(ours, vec![to])
    };
    assert_eq!(red.play(RED, step(1)).unwrap(), None);
    let mut blue = retaken(blue);
    assert!(!blue.opening(BLUE));
    let from = blue.leave(BLUE).unwrap();
    assert!(blue.others(BLUE, Some(&from)).is_none(), "Red's turn runs");
    assert_eq!(red.play(RED, step(2)).unwrap(), None);
    assert_eq!(red.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    waits_for(&mut blue, BLUE);
    let steps = |record: h3_map_view::engine::GameRecord| {
        let told = record.messages.into_iter().filter(|m| match m {
            ServerMessage::GameEvents { events, .. } => {
                let moved = |e: &GameEvent| {
                    matches!(
                        e,
                        GameEvent::Adventure {
                            event: AdventureEvent::HeroStepped { .. }
                        }
                    )
                };
                events.iter().any(moved)
            }
            _ => false,
        });
        told.count()
    };
    assert_eq!(steps(blue.since(BLUE, Some(&from)).unwrap().0), 1);
    assert_eq!(steps(blue.others(BLUE, Some(&from)).unwrap().0), 2);
}

/// `online`'s frames read until `player`'s turn runs.
fn waits_for(online: &mut Online, player: PlayerId) {
    for _ in 0..600 {
        online.listen().unwrap();
        if online.turn() == Some(player) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{player:?}'s turn did not come");
}
