//! Auto Combat, the Quick Combat setting and the hidden battle over the wire (E24 M8 T6c,
//! `docs/epics/E24-design-m8.md` §8.39) on the loopback host: a battle won under Auto Combat, the
//! question and the offer answered (the server's yes put in by a test's bot, `Asker`), the
//! setting sent where it differs, a hidden battle played by the server to its result (no battle
//! seat), its question waiting for the seat's answer.

use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_battle_client::live::Question;
use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommand as EngineCommand};
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::{GameEvent, GameQuestion, Pos as WirePos};
use h3_protocol::wire::{Outcome, ServerMessage, Side};

use super::{Loopback, uploaded_asking, uploaded_pair};
use crate::host::Host as _;
use crate::hot_seat::tests::{hero, walk};
use crate::play::tests::{MapFile, PEASANTS, peasants};
use crate::remote::Online;

/// The seat's player: Red.
const RED: PlayerId = PlayerId::new(0);

/// `online`'s battle `seat` fought to its end under Auto Combat over the wire, each question or
/// offer answered by `answer` (its OK where true): what was asked, in order.
fn auto_over_the_wire(
    online: &mut Online,
    seat: &mut GameSeat,
    answer: impl Fn(Question) -> bool,
) -> Vec<Question> {
    let mut asked = Vec::new();
    for _ in 0..4_000 {
        let refused = online.serve(seat).unwrap();
        assert!(refused.is_empty(), "{refused:?}");
        seat.poll(0).unwrap();
        if seat.over() {
            return asked;
        }
        if let Some(question) = seat.question() {
            asked.push(question);
            seat.reply(answer(question)).unwrap();
        } else if seat.turn().is_some() {
            seat.auto(true).unwrap();
        } else {
            // The turn's targets come later (asked without waiting): a short wait for them.
            let _ = online.host().wait(Duration::from_millis(100));
        }
    }
    panic!("the battle did not end");
}

/// `online` read until `done` holds (a few seconds at most).
fn listen_until(online: &mut Online, done: impl Fn(&Online) -> bool) {
    for _ in 0..200 {
        online.listen().unwrap();
        if done(online) {
            return;
        }
        let _ = online.host().wait(Duration::from_millis(50));
    }
    panic!("the seat's frames never told it");
}

/// Red's walk north, one step, onto the map's Peasants.
fn attack(online: &mut Online) {
    let (ours, at) = hero(online, RED);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
}

/// The battle's result as Red's record ends it, and the record checked the server's.
fn ended(online: &mut Online) -> Option<Outcome> {
    online.await_end().unwrap();
    online.returned();
    online.await_turn(RED).unwrap();
    let mut lines = Vec::new();
    crate::connect::checked(online, &mut lines).unwrap();
    assert!(
        lines[0].starts_with("the seat's record: the server's, messages 1 to "),
        "{lines:?}"
    );
    let text = online.record(RED).unwrap();
    let battles = h3_view::game_record::parse(&text).unwrap().battles();
    battles.last().and_then(|b| b.at.ended).map(|(_, r)| r)
}

/// Red's battle commands in `host`'s journal: those numbered by the seat, those the host played
/// as Red's.
fn battle_commands(host: &Loopback) -> (usize, usize) {
    let journal = host.journal(1);
    let battle = |c: &EngineCommand| matches!(c, EngineCommand::Battle(_));
    let numbered = (journal.iter())
        .filter(|e| matches!(e, GameEntry::Numbered(p, _, c) if *p == RED && battle(c)))
        .count();
    let hosted = (journal.iter())
        .filter(|e| matches!(e, GameEntry::Command(Actor::Player(p), c) if *p == RED && battle(c)))
        .count();
    (numbered, hosted)
}

#[test]
fn a_battle_is_won_under_auto_combat_over_the_wire() {
    // E24 M8 T6c (design-m8 §8.39, `MCL-STUB-31` lifted): Red's battle with fifteen Peasants, each
    // of Red's turns handed to the server under Auto Combat (`GameAuto`, the hero's cast asked):
    // the server's computer plays Red's side as Red's commands numbered by the seat, won; nothing
    // asked, nothing refused; the record the server's.
    let file = MapFile::with("auto-online", &peasants("[[2, 5]]", 15), &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("auto-online", &file.0, None);
    attack(&mut online);
    let mut seat = online.battle().unwrap();
    assert!(seat.takes_auto());
    let asked = auto_over_the_wire(&mut online, &mut seat, |_| false);
    assert_eq!(asked, []);
    let won = Outcome::Victory {
        side: Side::Attacker,
    };
    assert_eq!(ended(&mut online), Some(won));
    assert!(seat.over());
    let (numbered, hosted) = battle_commands(&host);
    assert!(numbered > 0 && hosted == 0, "{numbered} {hosted}");
}

#[test]
fn auto_combat_s_question_and_offer_are_answered_over_the_wire() {
    // E24 M8 T6c (design-m8 §8.39): a lone Pikeman against fifty Peasants under Auto Combat, the
    // server's computer asking at Red's first turn (`GameAsked` in reply to `GameAuto`, the
    // request's number not taken). Its Cancel (`GameAutoAnswer`): no question again, the side
    // played on to the hero's loss. Its OK: the offer of 100 gold asked in turn, whose Cancel is
    // the Retreat. Each answer played as Red's command numbered by the seat; the records the
    // server's.
    let file = MapFile::with("auto-asked", &peasants("[[0, 1]]", 50), &[PEASANTS]);
    for ok in [false, true] {
        let (mut online, _blue, host) = uploaded_asking("auto-asked", &file.0);
        attack(&mut online);
        let mut seat = online.battle().unwrap();
        let answer = |q| matches!(q, Question::Retreat) && ok;
        let asked = auto_over_the_wire(&mut online, &mut seat, answer);
        let result = ended(&mut online);
        if ok {
            assert_eq!(asked, [Question::Retreat, Question::Offer { price: 100 }]);
            let retreated = Outcome::Retreat {
                side: Side::Attacker,
            };
            assert_eq!(result, Some(retreated));
        } else {
            assert_eq!(asked, [Question::Retreat]);
            let lost = Outcome::Victory {
                side: Side::Defender,
            };
            assert_eq!(result, Some(lost));
        }
        let text = online.record(RED).unwrap();
        assert!(text.contains("GameAsked"), "{text}");
        assert!(!text.contains("GameRejected"));
        assert!(battle_commands(&host).0 > 0);
    }
}

#[test]
fn the_quick_combat_setting_goes_over_the_wire_where_it_differs() {
    // E24 M8 T6c (design-m8 §8.39): the seat's own player's setting sent as its numbered command
    // where its view holds another (none for the same), journaled as the seat's.
    let file = MapFile::with("quick-online", &peasants("[[2, 5]]", 15), &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("quick-online", &file.0, None);
    assert_eq!(online.quick_combat(false), Ok((0, None)));
    // `connect --quick-combat <day>` (a runner's): not before its day, then once, at the drop's
    // moment.
    let mut lines = Vec::new();
    online.host_mut().plan_quick_combat(Some(2));
    assert_eq!(online.quick_combat_due(&mut lines), Ok(false));
    online.host_mut().plan_quick_combat(Some(1));
    assert_eq!(online.dropped(&mut lines), Ok(false));
    assert_eq!(lines, ["day 1: Quick Combat on (1 sent)"]);
    assert_eq!(online.quick_combat_due(&mut lines), Ok(false));
    assert_eq!(online.quick_combat(true), Ok((0, None)));
    assert!(
        online
            .seat(RED)
            .unwrap()
            .view
            .as_ref()
            .unwrap()
            .quick_combat
    );
    let set = |on| EngineCommand::QuickCombat { on };
    let journal = host.journal(1);
    let numbered = |c: &EngineCommand| {
        (journal.iter())
            .any(|e| matches!(e, GameEntry::Numbered(p, _, command) if *p == RED && command == c))
    };
    assert!(numbered(&set(true)) && !numbered(&set(false)));
}

#[test]
fn a_hidden_battle_over_the_wire_is_the_server_s_to_its_result() {
    // E24 M8 T6c (design-m8 §8.39; GAM-BAT-017): Red's Quick Combat on, its walk onto the Peasants
    // begins a hidden battle (`BattleStarted::hidden`), which the server plays as Red's commands
    // (journaled unnumbered) to Red's win while the seat only reads: no battle seat asked for,
    // no question; the battle's frames in Red's record, which is the server's.
    let file = MapFile::with("hidden-online", &peasants("[[2, 5]]", 15), &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("hidden-online", &file.0, None);
    assert_eq!(online.quick_combat(true), Ok((1, None)));
    attack(&mut online);
    listen_until(&mut online, |o| o.fight_over(RED));
    assert_eq!(online.hidden_question(RED), None);
    let won = Outcome::Victory {
        side: Side::Attacker,
    };
    assert_eq!(ended(&mut online), Some(won));
    let text = online.record(RED).unwrap();
    let record = h3_view::game_record::parse(&text).unwrap();
    let hidden = record.messages.iter().any(|m| {
        matches!(m, ServerMessage::GameEvents { events, .. }
            if events.iter().any(|e| matches!(e, GameEvent::BattleStarted { hidden: true, .. })))
    });
    assert!(hidden);
    let (numbered, hosted) = battle_commands(&host);
    assert!(numbered == 0 && hosted > 0, "{numbered} {hosted}");
}

#[test]
fn a_hidden_battle_s_question_over_the_wire_waits_for_the_seat_s_answer() {
    // E24 M8 T6c (design-m8 §8.39): a lone Pikeman against fifty Peasants in Red's hidden battle,
    // the server's computer asking (`GameAsked` with no number): the battle waits. The seat's
    // OK goes as its next number (`GameAutoAnswer`), the offer asked in reply; its Cancel the
    // Retreat, the battle over. Both questions in Red's record, the answers Red's numbered
    // commands, the record the server's.
    let file = MapFile::with("hidden-asked", &peasants("[[0, 1]]", 50), &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_asking("hidden-asked", &file.0);
    assert_eq!(online.quick_combat(true), Ok((1, None)));
    attack(&mut online);
    listen_until(&mut online, |o| o.hidden_question(RED).is_some());
    assert_eq!(online.hidden_question(RED), Some(Question::Retreat));
    assert!(!online.fight_over(RED));
    online.answer_hidden(RED, true).unwrap();
    assert_eq!(
        online.hidden_question(RED),
        Some(Question::Offer { price: 100 })
    );
    online.answer_hidden(RED, false).unwrap();
    listen_until(&mut online, |o| o.fight_over(RED));
    assert_eq!(online.hidden_question(RED), None);
    let retreated = Outcome::Retreat {
        side: Side::Attacker,
    };
    assert_eq!(ended(&mut online), Some(retreated));
    let text = online.record(RED).unwrap();
    let record = h3_view::game_record::parse(&text).unwrap();
    let asked: Vec<(Option<u32>, GameQuestion)> = (record.messages.iter())
        .filter_map(|m| match m {
            ServerMessage::GameAsked { seq, question, .. } => Some((seq.is_some(), *question)),
            _ => None,
        })
        .map(|(numbered, q)| (numbered.then_some(0), q))
        .collect();
    assert_eq!(
        asked,
        [
            (None, GameQuestion::Retreat {}),
            (Some(0), GameQuestion::Offer { price: 100 })
        ]
    );
    // The record player shows both, answered as the record shows (E24 M8 T9, R6-5): the
    // question's OK, the offer's Cancel, the side having retreated; its OK had it surrendered.
    let shown = |surrendered: bool| {
        crate::hidden::asked_in(&record.messages, (0, u32::MAX), &|s| s == surrendered)
    };
    let offer = Question::Offer { price: 100 };
    assert_eq!(shown(false), [(Question::Retreat, true), (offer, false)]);
    assert_eq!(shown(true), [(Question::Retreat, true), (offer, true)]);
    let first = record.messages.iter().find_map(|m| match m {
        ServerMessage::GameAsked { n, .. } => Some(*n),
        _ => None,
    });
    let before = (0, first.unwrap() + 1);
    let alone = crate::hidden::asked_in(&record.messages, before, &|s| !s);
    assert_eq!(alone, [(Question::Retreat, true)]);
    let journal = host.journal(1);
    let retreat = EngineCommand::Battle(h3_battle::Command::Retreat);
    assert!(
        (journal.iter())
            .any(|e| matches!(e, GameEntry::Numbered(p, _, c) if *p == RED && *c == retreat))
    );
}

#[test]
fn a_script_s_auto_line_is_fought_over_the_wire_under_the_server_s_limit() {
    // E24 M8 T8a (the review's R1-7): the script's Auto Combat line over the wire waits for each
    // turn's targets and the other side's turns; its passes ran out before the first answer came.
    // The host closes a connection past twenty messages a second, as a server by default (R1-1).
    use crate::script::{Run, parse};
    let file = MapFile::with("auto-script", &peasants("[[2, 5]]", 15), &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("auto-script", &file.0, None);
    host.faults(|f| f.rate = Some(20));
    let (ours, at) = hero(&online, RED);
    let text = format!("0 to {ours} {},{},{}\n0 auto\n", at.x, at.y - 1, at.level);
    let mut run = Run::start(&online);
    for line in &parse(&text).unwrap() {
        run.step(&mut online, line).unwrap();
    }
    let played = run.finish(&online, 2);
    assert_eq!(
        (played.battles, played.refused),
        (1, 0),
        "{:?}",
        played.lines
    );
    assert!(
        played.lines.iter().any(|l| l.contains("Auto Combat: ")),
        "{:?}",
        played.lines
    );
    assert_eq!(online.host().news(), []);
}

#[test]
fn a_battle_line_without_its_battle_is_an_error_not_a_wait() {
    // E24 M8 T8a: Judgement Day's script had one attack more than its battle took (the engine's
    // computer player had changed since): the line waited for a battle that cannot begin in the
    // player's own turn. In another player's turn it waits, and ends as the game does.
    use crate::script::{Run, parse};
    let file = MapFile::with("auto-stale", &peasants("[[13, 20]]", 15), &[PEASANTS]);
    let (mut online, _blue, _host) = uploaded_pair("auto-stale", &file.0, None);
    let mut run = Run::start(&online);
    let lines = parse("0 battle defend\n").unwrap();
    let stale = run.step(&mut online, &lines[0]);
    assert_eq!(
        stale,
        Err("line 1 (colour 0): no battle is held".to_owned())
    );
}
