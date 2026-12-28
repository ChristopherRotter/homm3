//! A seat's connection lost, silent, refused and mended over the loopback host (E24 M8 T8a,
//! `docs/epics/E24-design-m8.md` §8.50 step 2; [`super::faults`]): what the server's limits do to
//! a waiting and to a busy seat, a command under way at a loss, what ends a seat for good.

use std::time::Duration;

use h3_contracts::PlayerId;
use h3_game::GameCommand as EngineCommand;
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::{ArtifactPlace, GameAnswer, GameCommand, GameQuery, TradeHeld};
use h3_protocol::wire::{GoodbyeReason, Refusal, ServerMessage};

use super::faults::{Cut, recorded_pair};
use super::{Loopback, answered, hear, hosted_pair, lock};
use crate::host::Host as _;
use crate::remote::{Anew, Gone, Heard, News, Online, Remote, SILENCE};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// Red's seat in its first turn, Blue's connection and their host.
fn pair(name: &str) -> (Online, Remote, Loopback) {
    let (online, blue, shared) = hosted_pair(name, None);
    (online, blue, Loopback(shared))
}

/// `online` read on until `done` holds (a few seconds at most): what happened to its connection.
fn until(online: &mut Online, done: impl Fn(&Online, &[News]) -> bool) -> Vec<News> {
    let mut news = Vec::new();
    for _ in 0..600 {
        online.listen().unwrap();
        news.extend(online.host().news());
        if done(online, &news) {
            return news;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("never: {news:?}");
}

/// Whether the seat re-joined.
fn back(news: &[News]) -> bool {
    matches!(news.last(), Some(News::Back(_)))
}

/// `player`'s End Turns in `host`'s journal.
fn ended(host: &Loopback, player: PlayerId) -> usize {
    let end = |e: &GameEntry| matches!(e, GameEntry::Numbered(p, _, EngineCommand::EndTurn) if *p == player);
    host.journal(1).iter().filter(|e| end(e)).count()
}

/// `online`'s record checked to be the server's.
fn whole(online: &mut Online) {
    let mut lines = Vec::new();
    crate::connect::checked(online, &mut lines).unwrap();
    assert!(
        lines[0].starts_with("the seat's record: the server's, messages 1 to "),
        "{lines:?}"
    );
}

#[test]
fn a_waiting_seat_speaks_before_the_server_s_idle_timeout() {
    // The review's R1-3 (R5-1): the server pings and closes a connection that sends no message for
    // its idle timeout; a seat in a wait with nothing to tell (a creator before the others joined,
    // a headless seat through a human's long turn) hears the pings alone, and must speak meanwhile.
    let (online, _blue, host) = pair("lost-idle");
    online.host().keep_alive_after(Duration::from_millis(150));
    // Blue's own connection does not speak: it is not under test.
    let blue = host.seats()[1];
    let spoke = |host: &Loopback| lock(&host.0).pings.values().sum::<u32>();
    host.faults(|f| {
        f.silent.insert(blue);
        f.ping = Some(Duration::from_millis(10));
    });
    // From its first word on, the idle time counts (the pair's joins took longer).
    while spoke(&host) == 0 {
        assert_eq!(online.host().wait(SILENCE), Ok(true));
        online.host().drain(&mut Vec::new()).unwrap();
    }
    host.faults(|f| f.idle = Some(Duration::from_millis(600)));
    let began = crate::remote::Sent::now();
    while began.elapsed() < Duration::from_millis(1_800) {
        let waited = online.host().wait(SILENCE);
        assert_eq!(waited, Ok(true), "{:?}", online.host().news());
        // Read: its own pongs.
        let mut told = Vec::new();
        online.host().drain(&mut told).unwrap();
        assert_eq!(online.host().news(), []);
    }
    assert!(spoke(&host) >= 4, "{}", spoke(&host));
}

#[test]
fn a_burst_of_queries_goes_at_the_client_s_pace() {
    // The review's R1-1: a server takes twenty messages a second of a connection and closes it at
    // one more; a battle's turn asks a query per castable spell at once. They wait their turn, a
    // command given behind them after them.
    let (mut online, _blue, host) = pair("lost-pace");
    host.faults(|f| f.rate = Some(20));
    let hero = (online.seat(RED).and_then(|s| s.view.clone()).unwrap()).hero_list[0];
    let queries: Vec<GameQuery> = (0..25)
        .map(|k| GameQuery::Moves { hero: hero + k })
        .collect();
    for query in queries.clone() {
        assert_eq!(online.ask(RED, query).unwrap(), None);
    }
    for query in queries {
        let (_, answer) = answered(&mut online, RED, query.clone());
        let GameQuery::Moves { hero: asked } = query else {
            unreachable!()
        };
        assert!(
            matches!(answer, Some(GameAnswer::Moves { hero: h, .. }) if h == asked),
            "{answer:?}"
        );
    }
    let given = online.play(RED, GameCommand::EndTurn {}).unwrap();
    assert_eq!(given, None);
    assert_eq!(online.host().news(), []);
    assert_eq!(ended(&host, RED), 1);
}

#[test]
fn a_connection_cut_re_joins_by_itself_and_the_record_stays_whole() {
    // The network drops Red's idle connection: the seat is down, its calls no error, until the
    // dial on its own thread re-took it by its token; the query asked meanwhile is answered, the
    // line said meanwhile heard. The record is the server's, a snapshot more in it.
    let (mut online, mut blue, host) = pair("lost-cut");
    let hero = (online.seat(RED).and_then(|s| s.view.clone()).unwrap()).hero_list[0];
    host.faults(|f| f.deaf = true);
    host.cut(host.seats()[0]);
    let lost = until(&mut online, |o, _| o.down());
    assert!(matches!(lost[..], [News::Lost(_)]), "{lost:?}");
    assert!(online.gone().is_none());
    // Away: a command does not go, a wait gives up after a moment, neither ends the seat.
    online.host().times(SILENCE, Duration::from_millis(50));
    assert_eq!(online.host().wait(SILENCE), Ok(false));
    let moves = GameQuery::Moves { hero };
    assert_eq!(online.ask(RED, moves.clone()).unwrap(), None);
    crate::play::Hosting::say(&mut online, None, "still here").unwrap();
    crate::play::Hosting::ping(&mut online).unwrap();
    assert_eq!(online.turn(), Some(RED));
    host.faults(|f| f.deaf = false);
    let news = until(&mut online, |_, news| back(news));
    let [News::Back(lines)] = &news[..] else {
        panic!("{news:?}")
    };
    let last = lines.last().unwrap();
    assert!(
        last.starts_with("re-joined after message ") && last.contains(" since, "),
        "{lines:?}"
    );
    assert!(!online.down() && online.host().anew().is_none());
    let (_, answer) = answered(&mut online, RED, moves);
    assert!(matches!(
        answer,
        Some(GameAnswer::Moves { moves: Some(_), .. })
    ));
    let line = Heard {
        from: RED,
        whisper: false,
        text: "still here".to_owned(),
    };
    assert_eq!(hear(&mut blue), [line]);
    assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    whole(&mut online);
    let record = online.record(RED).unwrap();
    assert_eq!(record.matches("\"GameSnapshot\"").count(), 2);
}

#[test]
fn what_a_trade_s_players_hold_is_said_and_told_afresh_after_a_command_and_a_re_join() {
    // E24 M6 T9 (design-m6 §6.61, protocol v166): the seat says what it holds once, again after a
    // command of its own and over a new connection; what it was told goes with its connection.
    let (mut online, _blue, host) = pair("lost-held");
    let view = online.seat(RED).and_then(|s| s.view.clone()).unwrap();
    let (hero, details) = (view.heroes.iter())
        .find_map(|h| Some((h.id, h.details.clone()?)))
        .unwrap();
    let place = Some(ArtifactPlace::Backpack { index: 0 });
    let said = |online: &Online| online.host().holds.get();
    online.host().hold(place).unwrap();
    online.host().hold(place).unwrap();
    assert_eq!(said(&online), place);
    assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    assert_eq!(said(&online), None);
    online.host().hold(place).unwrap();
    let held = TradeHeld {
        hero,
        details,
        facts: None,
    };
    let message = ServerMessage::TradeHeld {
        held: Some(Box::new(held.clone())),
    };
    host.send(host.seats()[0], &message, false);
    until(&mut online, |o, _| o.host().other_holds().is_some());
    assert_eq!(online.host().other_holds(), Some(held));
    // Lost: nothing is said meanwhile, all of it afresh once the seat is back.
    host.faults(|f| f.deaf = true);
    host.cut(host.seats()[0]);
    until(&mut online, |o, _| o.down());
    online.host().hold(None).unwrap();
    assert_eq!(said(&online), place);
    host.faults(|f| f.deaf = false);
    until(&mut online, |_, news| back(news));
    assert_eq!((said(&online), online.host().other_holds()), (None, None));
}

#[test]
fn a_command_cut_off_before_the_game_had_it_is_sent_again_once() {
    let (mut online, _blue, host) = pair("lost-before");
    let red = host.seats()[0];
    host.faults(|f| f.trap = Some((red, Cut::Before)));
    assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    assert_eq!(ended(&host, RED), 1);
    assert_ne!(online.turn(), Some(RED));
    assert!(matches!(
        online.host().news()[..],
        [News::Lost(_), News::Back(_)]
    ));
    whole(&mut online);
}

#[test]
fn a_command_whose_answer_was_cut_off_is_not_sent_again() {
    let (mut online, _blue, host) = pair("lost-after");
    let red = host.seats()[0];
    host.faults(|f| f.trap = Some((red, Cut::After)));
    assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    assert_eq!(ended(&host, RED), 1);
    assert_ne!(online.turn(), Some(RED));
    assert_eq!(online.host().anew(), None);
    whole(&mut online);
}

#[test]
fn a_command_left_at_a_long_loss_is_known_at_the_re_join() {
    // The connection does not come back while the command waits: it is given up as an error of a
    // seat that is down. The server had it (its view must open again), or never got it (never sent
    // again, its number the next one's).
    for (name, cut) in [
        ("lost-left-had", Cut::After),
        ("lost-left-not", Cut::Before),
    ] {
        let (mut online, _blue, host) = pair(name);
        let red = host.seats()[0];
        online.host().times(SILENCE, Duration::from_millis(50));
        host.faults(|f| (f.trap, f.deaf) = (Some((red, cut)), true));
        assert!(online.play(RED, GameCommand::EndTurn {}).is_err(), "{name}");
        assert!(online.down(), "{name}");
        host.faults(|f| f.deaf = false);
        until(&mut online, |_, news| back(news));
        let had = cut == Cut::After;
        assert_eq!(online.host().anew(), had.then_some(Anew::Taken), "{name}");
        assert_eq!(ended(&host, RED), usize::from(had), "{name}");
        if !had {
            assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
        }
        assert_eq!(ended(&host, RED), 1, "{name}");
        whole(&mut online);
    }
}

#[test]
fn a_battle_seat_s_command_left_at_a_long_loss_goes_at_the_re_join() {
    // A battle seat waits for its command's answer, so one the server never got is sent again once
    // the seat is back, with its number; its answer comes as any frame.
    let (mut online, _blue, host) = pair("lost-battle");
    let red = host.seats()[0];
    online.host().times(SILENCE, Duration::from_millis(50));
    host.faults(|f| (f.trap, f.deaf) = (Some((red, Cut::Before)), true));
    let mut told = Vec::new();
    let end = || GameCommand::EndTurn {};
    let given = online.host_mut().play(RED, Some(7), end(), &mut told);
    assert!(given.is_err() && online.down());
    // Another given while down waits alike, at once.
    assert!(
        online
            .host_mut()
            .play(RED, Some(8), end(), &mut told)
            .is_err()
    );
    host.faults(|f| f.deaf = false);
    until(&mut online, |o, _| o.turn() != Some(RED) && !o.down());
    assert_eq!(online.host().anew(), None);
    assert_eq!(ended(&host, RED), 1);
}

#[test]
fn a_silent_connection_counts_as_lost() {
    // The review's R1-6 (R5-4): the network goes away without a close; the window's passes only
    // poll. Past the silence the connection is given up and dialed again.
    let (mut online, _blue, host) = pair("lost-silent");
    host.faults(|f| f.ping = Some(Duration::from_millis(20)));
    online
        .host()
        .times(Duration::from_millis(250), Duration::from_millis(50));
    std::thread::sleep(Duration::from_millis(50));
    online.listen().unwrap();
    assert_eq!(online.host().news(), []);
    let red = host.seats()[0];
    host.faults(|f| f.silent.insert(red));
    let news = until(&mut online, |_, news| back(news));
    let [News::Lost(why), News::Back(_)] = &news[..] else {
        panic!("{news:?}")
    };
    assert!(why.starts_with("nothing from the server in "), "{why}");
}

#[test]
fn a_lost_seat_answers_a_wait_and_a_blocking_query_once_it_is_back() {
    let (online, _blue, host) = pair("lost-asked");
    let hero = (online.seat(RED).and_then(|s| s.view.clone()).unwrap()).hero_list[0];
    host.cut(host.seats()[0]);
    let moves = online.query(RED, GameQuery::Moves { hero });
    assert!(matches!(
        moves,
        Some(GameAnswer::Moves { moves: Some(_), .. })
    ));
    // The server's record too.
    host.cut(*host.seats().last().unwrap());
    assert!(online.host().fetch_record().is_ok());
}

#[test]
fn a_server_s_goodbye_is_a_loss_or_the_seat_s_end() {
    // A shutdown is a restart's: dialed again. A pause is not (a join resumes the game), nor
    // another connection's take of the seat, a hand-over, a void game: the calls fail with it.
    let goodbye = |reason| ServerMessage::Goodbye { reason };
    let (mut online, _blue, host) = pair("lost-shutdown");
    host.send(host.seats()[0], &goodbye(GoodbyeReason::Shutdown), true);
    let news = until(&mut online, |_, news| back(news));
    assert_eq!(news[0], News::Lost("goodbye: Shutdown".to_owned()));
    let ends = [
        (GoodbyeReason::Paused, Gone::Closed(GoodbyeReason::Paused)),
        (GoodbyeReason::Replaced, Gone::Replaced),
        (GoodbyeReason::HandedOver, Gone::HandedOver),
        (GoodbyeReason::CommandLimit, Gone::Void),
        (GoodbyeReason::Rekeyed, Gone::Closed(GoodbyeReason::Rekeyed)),
    ];
    for (reason, gone) in ends {
        let (mut online, _blue, host) = pair("lost-goodbye");
        let dials = host.faults(|f| f.dials);
        host.send(host.seats()[0], &goodbye(reason), true);
        let why = (0..600).find_map(|_| {
            std::thread::sleep(Duration::from_millis(5));
            online.listen().err()
        });
        assert_eq!(why, Some(format!("goodbye: {reason:?}")));
        assert_eq!(online.gone(), Some(&gone));
        assert!(!online.down());
        assert!(online.host().wait(SILENCE).is_err());
        assert!(online.play(RED, GameCommand::EndTurn {}).is_err());
        assert_eq!(host.faults(|f| f.dials), dials, "{reason:?}");
    }
}

#[test]
fn a_re_join_refused_for_good_ends_the_seat() {
    let (mut online, _blue, host) = pair("lost-refused");
    let red = host.seats()[0];
    lock(&host.0).games.clear();
    host.cut(red);
    let why = (0..600).find_map(|_| {
        std::thread::sleep(Duration::from_millis(5));
        online.listen().err()
    });
    assert_eq!(why.as_deref(), Some("refused: NoSuchGame"));
    assert_eq!(online.gone(), Some(&Gone::Refused(Refusal::NoSuchGame)));
}

#[test]
fn an_unattended_session_gives_up_a_server_that_stays_away() {
    let (mut online, _blue, host) = pair("lost-forever");
    online.host().unattended();
    online.host().give_up.set(Some(Duration::from_millis(100)));
    host.faults(|f| f.deaf = true);
    host.cut(host.seats()[0]);
    let why = (0..600).find_map(|_| {
        std::thread::sleep(Duration::from_millis(5));
        online.listen().err()
    });
    assert!(why.is_some_and(|w| w.starts_with("no connection in 100ms: ")));
}

#[test]
fn a_seat_s_turn_told_late_is_waited_for_by_its_command() {
    // The review's R1-4: Blue changes its Quick Combat in Red's turn; Red is told the command's
    // events, then its turn again. A command Red gives between the two waits for the turn, where
    // it was an error ("not the human in turn") that ended play.
    let (mut online, mut blue, host) = pair("lost-late");
    host.faults(|f| f.late_turns = Some(Duration::from_millis(200)));
    let on = GameCommand::QuickCombat { on: true };
    let mut told = Vec::new();
    assert_eq!(blue.play(BLUE, None, on, &mut told), Ok(Ok(())));
    for _ in 0..600 {
        online.listen().unwrap();
        if online.seat(RED).unwrap().legal.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(online.seat(RED).unwrap().legal, None);
    assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    assert_eq!(ended(&host, RED), 1);
}

#[test]
fn a_chat_line_around_a_re_join_is_heard() {
    // The review's R1-8 (R5-6): a line is in no record. One that came to the connection before a
    // planned drop and was not read, one that comes between the new join and its record.
    let (online, mut blue, host) = pair("lost-said");
    online.host().say(None, "before").unwrap();
    // Come, not read.
    std::thread::sleep(Duration::from_millis(200));
    host.faults(|f| f.greets = Some("between".to_owned()));
    let redial = blue.redial.clone();
    let ask = crate::remote::Ask::Join(1);
    let dial = crate::remote::Dial {
        address: &redial.address,
        ask: &ask,
        player: 1,
        computers: &[],
        token: None,
        name: &redial.name,
        pins: &redial.pins,
    };
    let mut lines = Vec::new();
    blue.rejoin(&dial, &mut lines).unwrap();
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("re-joined after message "),
        "{lines:?}"
    );
    // A planned drop is no loss the player is told of.
    assert_eq!(blue.news(), []);
    let mut told = Vec::new();
    blue.settle(&mut told).unwrap();
    let texts: Vec<String> = blue.heard().into_iter().map(|h| h.text).collect();
    assert_eq!(texts, ["before", "between"]);
}

#[test]
fn lines_over_the_server_s_pace_wait_and_outlive_the_connection() {
    // E24 M8, the second look: Red says twelve lines at once; those over the pace go later, in their
    // order, though the connection is lost under them; one refused all the same is told Red, whose
    // game goes on.
    let (mut online, mut blue, host) = pair("lost-lines");
    let typed: Vec<String> = (1..=12).map(|k| k.to_string()).collect();
    for line in &typed {
        online.host().say(None, line).unwrap();
    }
    let mut heard = Vec::new();
    let mut told = Vec::new();
    let mut hear = |online: &mut Online, blue: &mut Remote, until: usize| {
        for _ in 0..600 {
            let _ = online.host().wait(Duration::from_millis(10));
            online.listen().unwrap();
            let _ = blue.wait(Duration::from_millis(10));
            blue.settle(&mut told).unwrap();
            heard.extend(blue.heard().into_iter().map(|h| h.text));
            if heard.len() >= until {
                break;
            }
        }
        heard.clone()
    };
    assert_eq!(hear(&mut online, &mut blue, 8), typed[..8]);
    let red = host.seats()[0];
    host.cut(red);
    assert_eq!(hear(&mut online, &mut blue, 12), typed);
    let news = online.host().news();
    assert!(
        matches!(news[..], [News::Lost(_), News::Back(_)]),
        "{news:?}"
    );
    let reason = Refusal::TooManyLines;
    let red = *host.seats().last().unwrap();
    host.send(red, &ServerMessage::Refused { reason }, false);
    let mut news = Vec::new();
    for _ in 0..200 {
        let _ = online.host().wait(Duration::from_millis(10));
        online.listen().unwrap();
        news = online.host().news();
        if !news.is_empty() {
            break;
        }
    }
    assert_eq!(news, [News::Unsaid(reason)]);
    let lines: Vec<String> = news.into_iter().flat_map(News::lines).collect();
    assert_eq!(lines, ["a chat line refused: TooManyLines"]);
    assert_eq!(online.gone(), None);
}

#[test]
fn a_headless_session_s_connection_lost_at_a_day_comes_back_and_plays_on() {
    // `connect --lose 2`: Blue's connection closed under it at day 2, for two seconds; the report
    // tells the loss and the re-join, both play to the day limit, the record the server's.
    use super::{Game, OFFER, hosts, options, scratch, spawned};
    let (address, shared) = super::host();
    let dir = scratch("lost-headless");
    let creator = spawned(options(&address, Game::Offer(OFFER.to_owned()), 0, &dir, 3));
    hosts(&shared, 1);
    let mut joined = options(&address, Game::Join(1), 1, &dir, 3);
    joined.lose = Some(2);
    let mut lines = Vec::new();
    let blue = crate::connect::session(&joined, &mut lines);
    let (red, red_lines) = creator.join().unwrap();
    for done in [red.unwrap(), blue.unwrap()] {
        assert_eq!((done.turns, done.day), (3, 4), "{red_lines:?} {lines:?}");
    }
    let at = |line: &str| {
        let at = lines.iter().position(|l| l.starts_with(line));
        at.unwrap_or_else(|| panic!("{line}: {lines:?}"))
    };
    let closed = at("day 2: closed the connection");
    assert_eq!(
        at("the connection was lost: closed by `--lose`"),
        closed + 1
    );
    // The dial's lines behind it: the welcome, the clock, the join.
    let joined = at("re-joined after message ");
    assert!(joined >= closed + 5, "{lines:?}");
    assert_eq!(lines[joined - 1], "joined game 1 as player 1");
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("the seat's record: the server's, ")
    );
}

#[test]
fn a_server_s_restart_tells_the_game_afresh_and_the_seat_plays_on() {
    // The server restarts and restores its games: their numbers and records begin again from 1.
    // The re-join finds another record in place of its own: the seat's begins again too, the view
    // to be opened again; a command under way that the journal has is not given twice.
    let (mut online, _blue, host) = pair("lost-restart");
    // Restarted with nothing played, the record is the seat's own.
    host.restart(1);
    until(&mut online, |_, news| back(news));
    assert_eq!(online.host().anew(), None);
    whole(&mut online);
    for on in [true, false] {
        assert_eq!(online.quick_combat(on), Ok((1, None)));
    }
    host.restart(1);
    let news = until(&mut online, |_, news| back(news));
    let [News::Lost(_), News::Back(lines)] = &news[..] else {
        panic!("{news:?}")
    };
    assert!(
        lines.contains(&"the game told afresh: the server restarted".to_owned()),
        "{lines:?}"
    );
    until(&mut online, |o, _| o.turn() == Some(RED));
    assert_eq!(online.host().anew(), Some(Anew::Afresh));
    assert_eq!(online.host().anew(), None);
    assert_eq!(online.first(RED), Some(1));
    whole(&mut online);
    // Its End Turn journaled, its answer lost with the server.
    let red = *host.seats().first().unwrap();
    host.faults(|f| f.trap = Some((red, Cut::Restart)));
    assert_eq!(online.play(RED, GameCommand::EndTurn {}), Ok(None));
    assert_eq!(online.host().anew(), Some(Anew::Afresh));
    assert_eq!(ended(&host, RED), 1);
    assert_ne!(online.turn(), Some(RED));
    whole(&mut online);
}

#[test]
fn a_record_cut_while_the_seat_was_away_begins_anew_at_its_snapshot() {
    // The server's record bounded: what Blue missed is gone, its record begins past a gap at a
    // snapshot, which the seat folds; the view must open again.
    let (mut online, blue, host) = recorded_pair("lost-cut-record", 4 << 10);
    let mut blue = blue.seated();
    until(&mut blue, |o, _| o.seat(BLUE).unwrap().view.is_some());
    let before = blue.seat(BLUE).unwrap().told();
    host.faults(|f| f.deaf = true);
    host.cut(host.seats()[1]);
    // Red's settings, each told Blue's seat too: its record past its bound.
    for k in 0..60 {
        assert_eq!(online.quick_combat(k % 2 == 0), Ok((1, None)));
    }
    host.faults(|f| f.deaf = false);
    until(&mut blue, |_, news| back(news));
    assert_eq!(blue.host().anew(), Some(Anew::Cut));
    assert!(blue.first(BLUE) > Some(before + 1));
    let mut lines = Vec::new();
    crate::connect::checked(&mut blue, &mut lines).unwrap();
    assert!(lines[0].starts_with("the seat's record: the server's, "));
}
