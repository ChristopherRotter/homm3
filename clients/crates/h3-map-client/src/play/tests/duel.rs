//! Two humans' battle over the wire in both views (E24 M8 T6b2, design-m8 §8.37): the attacker's
//! turn's timer stopped through it, the defender's box-less battle on another human's walk, each
//! side's chess clock read as the window reads it (its warnings and its run-out); and the same
//! battle without a limit, the default (E24 M8, §8.55), both players talking in its chat.

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::{ChatLine, ClockArt, DuelSaid, DuelWarnings, Line, Linked, Said, Warning};
use h3_protocol::session::game::{Allowance, Clock};
use h3_protocol::wire::game::Pos as WirePos;
use h3_protocol::wire::{Outcome, Seat, ServerMessage, Side};
use h3_ui::chat::Sent;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;

use super::{CASTLE, MapFile, attack, online_view, played_now, waited_on};
use crate::battles::Samples;
use crate::hot_seat::tests::{hero, strike};
use crate::play::{Kept, Viewed};
use crate::remote::tests::{Loopback, rules as host_rules, uploaded_clocked, uploaded_pair};
use crate::remote::{Online, Remote};
use crate::window::talk::Talk;
use crate::window::{Ended, Session, SideClock};

/// A host pass of `viewed`'s battle `seat` at the view's `now` as the window makes it (E24 M8
/// T6b2): the session's pass, the side's clock read and its warnings polled (made at the first
/// reading from the allowance's base), the seat polled and, where it `plays`, its turn struck.
fn duel_pass(
    viewed: &mut Viewed<'_, Remote>,
    seat: &mut GameSeat,
    now: u64,
    (warnings, plays): (&mut Option<DuelWarnings>, bool),
) -> (Option<SideClock>, Option<DuelSaid>) {
    let refused = viewed.serve(seat).unwrap();
    assert!(refused.is_empty(), "{refused:?}");
    let side = viewed.side_clock(now, seat.seat() == Seat::Attacker);
    let said = side.and_then(|c| {
        let w = warnings.get_or_insert_with(|| DuelWarnings::new(c.base));
        w.poll(c.left, c.running)
    });
    seat.poll(0).unwrap();
    if plays && let Some((legal, _)) = seat.turn() {
        let command = strike(legal);
        seat.send(command).unwrap();
    }
    (side, said)
}

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// `kept` with the clock last told `seat`'s player read at the view's 1 s.
fn clocked((seat, player): (&Online, PlayerId), kept: &mut Kept) {
    kept.clocked = (seat.seat(player).unwrap().clocked(), 1_000);
}

/// Blue's seat read until its first view is told.
fn told_view(blue: &mut Online) {
    for _ in 0..500 {
        blue.listen().unwrap();
        if blue.seat(BLUE).and_then(|s| s.view.as_ref()).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Red's hero `ours` walks two steps east at the host's 9 s and attacks Blue's: the battle's seats
/// in both views, Red's turn's timer stopped with its 51 s, Blue's battle on Red's walk after its
/// two steps.
pub(super) fn met(
    red: &mut Viewed<'_, Remote>,
    defender: &mut Viewed<'_, Remote>,
    (ours, at): (u16, WirePos),
    host: &Loopback,
) -> (GameSeat, GameSeat) {
    assert!(red.tick(1_000).unwrap());
    assert!(defender.waits() && defender.tick(1_000).unwrap());
    host.elapse(1, 9_000);
    let path = (1..=3).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(red.walk(10_000, ours, path).unwrap(), None);
    let stopped = |red: &Viewed<'_, Remote>| {
        let clock = red.hot.seat(RED).and_then(|s| s.clock);
        clock.and_then(|c| c.turn).is_some_and(|t| !t.running)
    };
    for _ in 0..500 {
        assert!(red.tick(10_000).unwrap());
        if stopped(red) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(red.turn_left(30_000), Some(51_000));
    let red_seat = red.shown_battle(10_000).unwrap();
    assert_eq!(red_seat.seat(), Seat::Attacker);
    // Blue's waiting view holds the battle on Red's walk, after its two steps.
    for _ in 0..1_000 {
        assert_ne!(defender.waited(10_000).unwrap(), Ended::Again);
        if defender.hot.fighting() == Some(BLUE) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let played = played_now(defender);
    let defended = played.defended.last().unwrap().clone();
    assert_eq!((defended.player, defended.winner), (0, None));
    let other = (played.others.iter())
        .find(|o| o.turn == defended.turn)
        .unwrap();
    let walk = &other.walks[defended.walk];
    assert!(other.open && defended.moves == walk.ends.len() && defended.moves > 0);
    let blue_seat = defender.shown_battle(10_000).unwrap();
    assert_eq!(blue_seat.seat(), Seat::Defender);
    (red_seat, blue_seat)
}

/// The texts the chat shows.
fn texts() -> Catalogue {
    let json = r#"{ "map": { "clock": { "system": "<S>:" }, "chat": { "line": "{{name}}: {{text}}",
        "ping-word": "ping" } }, "player-colour": { "0": "red", "1": "blue" } }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn a_battle_without_a_limit_holds_the_turn_and_both_talk_in_its_chat() {
    // E24 M8 (design-m8 §8.55): the same attack under a minute's turns, no limit set for battles.
    // Red's turn's timer stops with 51 s left and no battle clock is told; an hour of the host's
    // clock later nobody's side is the computer's. A line Red types in its battle shows in both
    // battles' chats, one of the map's lines above it; the battle's chat goes back to the map.
    // Played to its end by hand, Red's turn goes on with its 51 s.
    let file = MapFile::with("online-open", &attack("[[12, 2]]", "[[0, 20]]"), &[CASTLE]);
    let (mut online, blue, host) = uploaded_pair("online-open", &file.0, Some(60_000));
    host.elapse(1, 0);
    let mut blue = blue.seated();
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (mut kept_red, mut kept_blue) = (Kept::default(), Kept::default());
    clocked((&online, RED), &mut kept_red);
    told_view(&mut blue);
    clocked((&blue, BLUE), &mut kept_blue);
    let ours = hero(&online, RED);
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept_red);
    let mut defender = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
    let (mut red_seat, mut blue_seat) = met(&mut red, &mut defender, ours, &host);
    let clock = red.hot.seat(RED).and_then(|s| s.clock).unwrap();
    assert_eq!(clock.battle, None);
    assert!(red.turn_held() && !defender.turn_held());
    let art = ClockArt {
        entries: 20,
        life: 20_000,
        ..ClockArt::default()
    };
    let (texts, samples) = (texts(), Samples::new());
    let kept = [ChatLine {
        said: Said::Player(Line {
            from: 1,
            to: None,
            whisper: false,
            text: "come".to_owned(),
        }),
        drawn: Some(3_000),
    }];
    let show = (&texts, &art, &samples);
    let mut red_talk = Talk::new(&red, show, (&kept, 9_000), 10_000);
    let mut blue_talk = Talk::new(&defender, show, (&[], 9_000), 10_000);
    // Each chat's first pass gives its lines; then only what changes.
    let open = || (Vec::new(), false);
    let first = red_talk.pass(&mut red, (&mut red_seat, 10_000), open());
    assert_eq!(first.unwrap().chat, Some(vec!["Blue: come".to_owned()]));
    let first = blue_talk.pass(&mut defender, (&mut blue_seat, 10_000), open());
    assert_eq!(first.unwrap().chat, Some(Vec::new()));
    let typed = vec![Sent {
        to: None,
        text: "hello".to_owned(),
    }];
    let said = red_talk
        .pass(&mut red, (&mut red_seat, 11_000), (typed, false))
        .unwrap();
    let both = ["Blue: come", "Red: hello"].map(str::to_owned).to_vec();
    assert_eq!(said.chat, Some(both));
    assert_eq!(said.notes, ["a line in the chat: Red: hello"]);
    // Behind a dialog over Blue's battle the line waits, as the original's; once it closed it shows.
    for _ in 0..40 {
        let covered = (Vec::new(), true);
        let served = blue_talk.pass(&mut defender, (&mut blue_seat, 11_000), covered);
        let served = served.unwrap();
        assert!(served.chat.is_none() && served.sounds.is_empty() && served.notes.is_empty());
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut heard = None;
    for _ in 0..1_000 {
        let served = blue_talk.pass(&mut defender, (&mut blue_seat, 11_000), open());
        heard = served.unwrap().chat;
        if heard.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(heard, Some(vec!["Red: hello".to_owned()]));
    // An hour on: no clock of a side, nobody's side played for it.
    host.elapse(1, 3_600_000);
    assert_eq!(red.side_clock(3_600_000, true), None);
    assert_eq!(defender.side_clock(3_600_000, false), None);
    let commands = host.journal(1).len();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(host.journal(1).len(), commands);
    // Its time over the battle's chat, the map's by the map's clock: Red's line drawn 1 s in.
    let left = red_talk.left(12_000);
    let drawn: Vec<_> = left.iter().map(|l| l.drawn).collect();
    assert_eq!(drawn, [Some(1_000), Some(8_000)]);
    for _ in 0..4_000 {
        let strikes = [
            (&mut red as &mut dyn Session, &mut red_seat),
            (&mut defender, &mut blue_seat),
        ];
        for (view, seat) in strikes {
            assert_eq!(view.serve(seat).unwrap(), Vec::<String>::new());
            seat.poll(0).unwrap();
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                seat.send(command).unwrap();
            }
        }
        if red_seat.over() && blue_seat.over() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(red_seat.over() && blue_seat.over());
    assert_eq!(red.side_clock(3_600_000, true), None);
    assert!(red.returned(3_600_000).unwrap());
    assert_eq!(red.battle_ran(3_600_000), Some(0));
    assert_eq!(red.turn_left(3_600_000), Some(51_000));
    assert!(!red.turn_held());
}

#[test]
fn a_defender_who_leaves_the_game_has_retreated_and_is_told_in_the_battle_first() {
    // E24 M8 T10 (design-m8 §8.56; MCL-Q152, the original's `network_player_left`): the same attack,
    // Blue resigns in it. Red's battle ends as Blue's retreat, its seat telling that Blue left (the
    // window's box before the result window); the chat's line of the leaving waits for the map.
    let file = MapFile::with("online-left", &attack("[[12, 2]]", "[[0, 20]]"), &[CASTLE]);
    let (mut online, blue, host) = uploaded_pair("online-left", &file.0, Some(60_000));
    host.elapse(1, 0);
    let mut blue = blue.seated();
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (mut kept_red, mut kept_blue) = (Kept::default(), Kept::default());
    clocked((&online, RED), &mut kept_red);
    told_view(&mut blue);
    clocked((&blue, BLUE), &mut kept_blue);
    let ours = hero(&online, RED);
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept_red);
    let mut defender = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
    let (mut red_seat, _blue_seat) = met(&mut red, &mut defender, ours, &host);
    assert_eq!(red.hot.leaver(RED), None);
    let left = Said::Link(Linked::Left(1));
    assert!(!red.heard().contains(&left) && !red_seat.left());
    assert_eq!(defender.hot.host().resign().unwrap(), None);
    for _ in 0..1_000 {
        red.serve(&mut red_seat).unwrap();
        red_seat.poll(0).unwrap();
        if red_seat.over() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(red_seat.over() && red_seat.left());
    let ended = red_seat.record().unwrap().messages.iter().rev();
    let result = ended.clone().find_map(|m| match m {
        ServerMessage::GameEnded { result, .. } => Some(*result),
        _ => None,
    });
    let side = Side::Defender;
    assert_eq!(result, Some(Outcome::Retreat { side }));
    assert_eq!(red.hot.leaver(RED), Some(1));
    assert!(!red.heard().contains(&left));
    // Back on the map, Red's turn running on: the line.
    assert!(red.returned(12_000).unwrap());
    assert_eq!(red.hot.leaver(RED), None);
    assert!(red.heard().contains(&left));
}

#[test]
fn two_humans_battle_in_both_views_the_idle_side_warned_then_played_out() {
    // E24 M8 T6b2 (design-m8 §8.37): Red's two Angels walk two steps east at the host's 9 s and
    // attack Blue's twenty Pikemen, both seats human, the turns a minute. Red's turn's timer stops
    // with the battle (51 s left, SRV-Q32); Blue's waiting view holds the battle on Red's walk (no
    // box, no cover). Red plays at once, Blue idles: Blue's clock (three minutes) warns by the turn
    // timer's schedule as Blue's view counts it down between the server's tellings, then the host's
    // clock runs it out: the server's computer plays Blue's side, Blue's view says so once. Red
    // wins; its turn's timer resumed with its 51 s whole, nothing of the battle's taken. Blue's
    // record ends the defended battle with its hero off; Blue's view waits on to its turn. Both
    // records are the server's.
    let file = MapFile::with("online-duel", &attack("[[12, 2]]", "[[0, 20]]"), &[CASTLE]);
    let clock = Clock {
        turn_ms: Some(60_000),
        begin_ms: None,
        screen_ms: None,
        battle: Some(Allowance {
            base_ms: 180_000,
            increment_ms: 10_000,
        }),
        ..Clock::UNLIMITED
    };
    let (mut online, blue, host) = uploaded_clocked("online-duel", &file.0, clock);
    host.elapse(1, 0);
    let mut blue = blue.seated();
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (mut kept_red, mut kept_blue) = (Kept::default(), Kept::default());
    clocked((&online, RED), &mut kept_red);
    told_view(&mut blue);
    clocked((&blue, BLUE), &mut kept_blue);
    let ours = hero(&online, RED);
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept_red);
    let mut defender = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
    let (mut red_seat, mut blue_seat) = met(&mut red, &mut defender, ours, &host);
    // Red's first command at once: Red's clock stopped with its increment, Blue's running, its
    // turn shown.
    let (mut red_warned, mut blue_warned) = (None, None);
    let (mut red_said, mut blue_said) = (Vec::new(), Vec::new());
    let mut clocks = (None, None);
    for _ in 0..2_000 {
        let (r, said) = duel_pass(&mut red, &mut red_seat, 10_000, (&mut red_warned, true));
        red_said.extend(said);
        let (b, said) = duel_pass(
            &mut defender,
            &mut blue_seat,
            10_000,
            (&mut blue_warned, false),
        );
        blue_said.extend(said);
        clocks = (r, b);
        // Blue's turn shown (its targets come): the human's to play.
        let shown = blue_seat.turn().is_some();
        if r.is_some_and(|c| !c.running) && b.is_some_and(|c| c.running) && shown {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let side = |left, running| {
        Some(SideClock {
            base: 180_000,
            left,
            running,
        })
    };
    assert_eq!(clocks, (side(190_000, false), side(180_000, true)));
    // Blue idle: its view counts its clock down by its own clock between the server's tellings.
    for now in [11_000, 56_000, 146_000, 181_000, 188_500, 190_000] {
        let (_, said) = duel_pass(
            &mut defender,
            &mut blue_seat,
            now,
            (&mut blue_warned, false),
        );
        blue_said.extend(said);
    }
    let seconds = |s| DuelSaid::Warning(Warning::Seconds(s));
    let warned = [
        DuelSaid::Warning(Warning::Minutes(22)),
        seconds(44),
        seconds(9),
        seconds(1),
    ];
    assert_eq!(blue_said, warned);
    // The host's clock past Blue's three minutes: the server's computer plays Blue's side.
    host.elapse(1, 190_000);
    for _ in 0..4_000 {
        let (_, said) = duel_pass(&mut red, &mut red_seat, 200_000, (&mut red_warned, true));
        red_said.extend(said);
        let (b, said) = duel_pass(
            &mut defender,
            &mut blue_seat,
            200_000,
            (&mut blue_warned, false),
        );
        blue_said.extend(said);
        if said.is_some() {
            assert_eq!(b, side(0, false));
        }
        if red_seat.over() && blue_seat.over() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(red_seat.over() && blue_seat.over());
    assert_eq!(red_said, []);
    assert_eq!(blue_said[..warned.len()], warned);
    assert_eq!(blue_said[warned.len()..], [DuelSaid::Out]);
    // Red's turn runs on, its timer resumed with its 51 s whole.
    assert!(red.returned(200_000).unwrap());
    assert_eq!(red.battle_ran(200_000), Some(0));
    assert_eq!(red.turn_left(200_000), Some(51_000));
    assert_eq!(red.side_clock(200_000, true), None);
    // Blue's view waits on: no turn's time; its record ends the battle with its hero off.
    assert!(!defender.returned(200_000).unwrap());
    assert_eq!(defender.battle_ran(200_000), None);
    let played = played_now(&defender);
    let ended = played.defended.last().unwrap();
    assert_eq!((ended.winner, ended.lost.len()), (Some(0), 1));
    // Red's End Turn: Blue's view waits on to its turn.
    assert_eq!(red.end_turn(201_000).unwrap(), Ended::Waits);
    waited_on(&mut defender, 202_000);
    drop((red, defender));
    for seat in [&mut online, &mut blue] {
        let mut lines = Vec::new();
        crate::connect::checked(seat, &mut lines).unwrap();
        assert!(
            lines[0].starts_with("the seat's record: the server's, messages 1 to "),
            "{lines:?}"
        );
    }
}
