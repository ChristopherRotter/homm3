//! A human's battles held in a row (E24 M8 T8a, `docs/epics/E24-design-m8.md` §8.50 step 1): a
//! server's messages written here, told piecemeal as a connection tells them; a battle over
//! before its first command in the hot seat.

use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_protocol::wire::Outcome;
use h3_protocol::wire::game::GameManifest;

use super::*;

/// A server's connection as far as the frames go: nothing of it but what the test tells.
struct Frames(GameManifest);

impl Host for Frames {
    fn play(
        &mut self,
        _: PlayerId,
        _: Option<u32>,
        command: GameCommand,
        _: &mut Vec<Told>,
    ) -> Result<Result<(), GameReject>, String> {
        Err(format!("sent: {command:?}"))
    }

    fn query(&self, _: PlayerId, _: GameQuery) -> Option<GameAnswer> {
        None
    }

    fn targets(&self, _: PlayerId, _: Query) -> Option<Vec<h3_protocol::wire::Target>> {
        None
    }

    fn manifest(&self) -> &GameManifest {
        &self.0
    }

    fn game(&self) -> u32 {
        1
    }

    fn settle(&mut self, _: &mut Vec<Told>) -> Result<(), String> {
        Ok(())
    }

    fn elapse(&mut self, _: u64, _: &mut Vec<Told>) -> Result<(), String> {
        Ok(())
    }

    fn deadline(&self) -> Option<u64> {
        None
    }

    fn artifact_held(&self, _: PlayerId, _: (u16, u16), _: &Held) -> Option<Read> {
        None
    }

    fn seat_number(&self, seq: u32) -> u32 {
        seq
    }

    fn whole(&self) -> bool {
        false
    }

    fn wait(&self, within: Duration) -> Result<bool, String> {
        Err(format!("nothing in {within:?}"))
    }

    fn auto(
        &mut self,
        _: PlayerId,
        _: Option<u32>,
        _: Auto,
        _: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String> {
        Err("sent".to_owned())
    }
}

const RED: PlayerId = PlayerId::new(0);

/// A battle's start by the hero `hero` against another, on its tile.
fn start(hero: u16) -> GameEvent {
    GameEvent::BattleStarted {
        heroes: [Some(hero), Some(hero + 1)],
        tile: WirePos {
            x: 3,
            y: 3,
            level: 0,
        },
        hidden: false,
    }
}

/// Its end, the attacker's win.
fn end(hero: u16) -> GameEvent {
    GameEvent::BattleEnded {
        heroes: [Some(hero), Some(hero + 1)],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    }
}

/// Red's seat of a server's game told its snapshot, and a battle's snapshot for Red's side, both
/// taken from the hot seat's `AMBUSH`; the messages after them the test's.
fn seated(name: &str) -> (Seats<Frames>, ServerMessage) {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new(&format!("fights-{name}"), AMBUSH);
    let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let view = hot.seat(RED).unwrap().view.clone().unwrap();
    let (ours, at) = hero(&hot, RED);
    let east = WirePos { x: at.x + 1, ..at };
    assert_eq!(hot.play(RED, walk(ours, vec![east])).unwrap(), None);
    let snapshot = hot.told[0]
        .iter()
        .find(|m| matches!(m, ServerMessage::Snapshot { .. }))
        .unwrap()
        .clone();
    let host = Frames(hot.host.manifest().clone());
    let mut seats = Seats::hosting(host, vec![Seat::new(RED, 0, true, None)], 0);
    tell(
        &mut seats,
        ServerMessage::GameSnapshot {
            n: 1,
            observation: view,
        },
    );
    (seats, snapshot)
}

fn tell(seats: &mut Seats<Frames>, message: ServerMessage) {
    seats.deliver(vec![Told::Frame(RED, message)]).unwrap();
}

fn events(seats: &mut Seats<Frames>, events: Vec<GameEvent>) {
    let n = seats.seat(RED).unwrap().told() + 1;
    tell(seats, ServerMessage::GameEvents { n, events });
}

/// The battle's snapshot told next.
fn opened(seats: &mut Seats<Frames>, snapshot: &ServerMessage) {
    let ServerMessage::Snapshot { observation, .. } = snapshot.clone() else {
        unreachable!()
    };
    let n = seats.seat(RED).unwrap().told() + 1;
    tell(seats, ServerMessage::Snapshot { n, observation });
}

#[test]
fn a_battle_begun_before_the_one_shown_returned_waits_behind_it() {
    // The computer's last command of one battle and its next attack in one message (the review's
    // R6-1): the first closed, still the one shown, its seat's record ended; the second held behind
    // it with its question, shown once the first is handed back.
    let (mut hot, snapshot) = seated("row");
    events(&mut hot, vec![start(0)]);
    assert_eq!(hot.fighting(), None);
    opened(&mut hot, &snapshot);
    assert_eq!((hot.fighting(), hot.began(RED)), (Some(RED), Some(2)));
    assert!(!hot.fight_over(RED));
    events(&mut hot, vec![end(0), start(4)]);
    // Told between a command's events and the snapshot of the battle they start.
    let n = hot.seat(RED).unwrap().told() + 1;
    let facts = Vec::new();
    tell(&mut hot, ServerMessage::GameFacts { n, facts });
    assert!(hot.fight_over(RED));
    opened(&mut hot, &snapshot);
    assert_eq!((hot.began(RED), hot.fight_over(RED)), (Some(2), true));
    let n = hot.seat(RED).unwrap().told() + 1;
    let question = GameQuestion::Retreat {};
    let seq = None;
    tell(&mut hot, ServerMessage::GameAsked { n, seq, question });
    assert_eq!(hot.hidden_question(RED), None);
    let mut seat = hot.battle_at(RED, 2).unwrap();
    seat.poll(0).unwrap();
    assert!(seat.over());
    // What its seat still sends goes nowhere: the server would play it in the second.
    let ahead = hot.battle_ahead(RED, 4).unwrap();
    assert!(!ahead.over());
    assert!(hot.battle_ahead(RED, 3).is_none());
    hot.returned();
    assert_eq!((hot.began(RED), hot.fight_over(RED)), (Some(4), false));
    assert_eq!(hot.hidden_question(RED), Some(Question::Retreat));
    assert!(!hot.battle_at(RED, 4).unwrap().over());
    events(&mut hot, vec![end(4)]);
    assert!(hot.fight_over(RED));
    // Over and never handed over, it is dropped for a later one's hand-over; none is held then.
    assert!(hot.battle_at(RED, 9).is_none());
    assert_eq!(hot.fighting(), None);
}

#[test]
fn a_battle_over_in_the_message_that_starts_it_is_held_closed() {
    // The review's R1-2: its snapshot, the battle as it ended, comes right after its events; it is
    // held closed. Without one (a server's before E24 M8 T8a) no wait holds the start.
    let (mut hot, snapshot) = seated("over");
    events(&mut hot, vec![start(0), end(0)]);
    opened(&mut hot, &snapshot);
    assert!(hot.fight_over(RED));
    assert!(hot.battle_at(RED, 2).unwrap().over());
    hot.returned();
    events(&mut hot, vec![start(4), end(4)]);
    assert!(hot.opening[0].is_some());
    let n = hot.seat(RED).unwrap().told() + 1;
    let facts = Vec::new();
    tell(&mut hot, ServerMessage::GameFacts { n, facts });
    assert_eq!((hot.opening[0].clone(), hot.fighting()), (None, None));
    // One the seat only sees: its start waits for no snapshot once the turn is told.
    events(&mut hot, vec![start(6)]);
    let n = hot.seat(RED).unwrap().told() + 1;
    let (legal, castable) = (Vec::new(), Vec::new());
    tell(&mut hot, ServerMessage::GameTurn { n, legal, castable });
    assert_eq!((hot.opening[0].clone(), hot.fighting()), (None, None));
}

#[test]
fn a_battle_seat_of_a_battle_over_sends_nothing_more() {
    let (mut hot, snapshot) = seated("sends");
    events(&mut hot, vec![start(0)]);
    opened(&mut hot, &snapshot);
    let n = hot.seat(RED).unwrap().told() + 1;
    let legal = vec![GameCommand::Battle {
        command: Command::Defend {},
    }];
    let castable = Vec::new();
    tell(&mut hot, ServerMessage::GameTurn { n, legal, castable });
    let mut seat = hot.battle().unwrap();
    seat.poll(0).unwrap();
    seat.take_outgoing();
    seat.send(Command::Defend {}).unwrap();
    events(&mut hot, vec![end(0), start(4)]);
    opened(&mut hot, &snapshot);
    // The host refuses to send at all: nothing was given to it.
    assert_eq!(hot.serve(&mut seat), Ok(Vec::new()));
    seat.poll(0).unwrap();
    assert!(seat.over());
}

#[test]
fn a_snapshot_forgets_the_clock_told_before_it() {
    // The review's R1-5: the server tells a clock after a snapshot only where a timer runs or the
    // game waits; a wait told before it is over then.
    let (mut hot, _) = seated("clock");
    let view = hot.seat(RED).unwrap().view.clone().unwrap();
    let clock = GameClock {
        waits: true,
        ..GameClock::default()
    };
    tell(&mut hot, ServerMessage::GameClock { n: 2, clock });
    assert_eq!(hot.seat(RED).unwrap().clock, Some(clock));
    let observation = view;
    tell(&mut hot, ServerMessage::GameSnapshot { n: 3, observation });
    assert_eq!(hot.seat(RED).unwrap().clock, None);
    assert_eq!(hot.seat(RED).unwrap().clocked(), 3);
}

#[test]
fn a_message_past_the_last_number_is_an_error() {
    // The review's R1-9: a snapshot may follow any gap, so its number may be the last there is.
    let (mut hot, _) = seated("last");
    let observation = hot.seat(RED).unwrap().view.clone().unwrap();
    let n = u32::MAX;
    tell(&mut hot, ServerMessage::GameSnapshot { n, observation });
    let facts = Vec::new();
    let next = ServerMessage::GameFacts { n: 1, facts };
    let told = hot.deliver(vec![Told::Frame(RED, next)]);
    assert_eq!(told, Err("colour 0: message 1 after 4294967295".to_owned()));
    assert!(hot.record(RED).is_some());
}

#[test]
fn a_lone_weak_stack_s_siege_is_over_before_its_first_command() {
    // The Castle's towers shoot before any stack: Red's one Peasant falls inside the walk that
    // begins the siege. The hot seat holds the battle, over, its seat on it; its return passes on
    // the turn, which runs on.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("fights-siege", SIEGE, &[crate::play::tests::CASTLE]);
    let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let (ours, at) = hero(&hot, RED);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(hot.play(RED, walk(ours, vec![north])).unwrap(), None);
    assert!(hot.fight_over(RED));
    let began = hot.began(RED).unwrap();
    let mut seat = hot.battle_at(RED, began).unwrap();
    seat.poll(0).unwrap();
    assert!(seat.over() && seat.turn().is_none());
    assert_eq!(hot.returned(), Some(RED));
}

/// Red's snapshot numbered `n` told, holding the battle of `snapshot` where one is given.
fn snapshot_of(hot: &mut Seats<Frames>, n: u32, battle: Option<&ServerMessage>) {
    let mut observation = hot.seat(RED).unwrap().view.clone().unwrap();
    observation.battle = battle.map(|m| match m {
        ServerMessage::Snapshot { observation, .. } => observation.clone(),
        _ => unreachable!(),
    });
    tell(hot, ServerMessage::GameSnapshot { n, observation });
}

#[test]
fn a_battle_known_from_the_game_s_snapshot_alone_is_held() {
    // E24 M8 T8a step 3: a client that never had the battle's start (it kept nothing, or the server
    // cut its record): the game's snapshot holds the battle, the fresh one of a later re-join is the
    // same battle's. Past a gap the battles held are those of the record before: the seat in hand is
    // of none held now.
    let (mut hot, snapshot) = seated("unstarted");
    snapshot_of(&mut hot, 2, Some(&snapshot));
    assert!(hot.fights_on(RED) && !hot.unseen(RED));
    assert_eq!(hot.began(RED), Some(2));
    let mut seat = hot.battle_at(RED, 2).unwrap();
    snapshot_of(&mut hot, 3, Some(&snapshot));
    assert_eq!((hot.fights.len(), hot.renewed()), (1, 0));
    assert_eq!(hot.serve(&mut seat), Ok(Vec::new()));
    seat.poll(0).unwrap();
    assert!(!seat.over());
    // Its own question, told by a frame.
    let ask = |hot: &mut Seats<Frames>, seq| {
        let n = hot.seat(RED).unwrap().told() + 1;
        let question = GameQuestion::Retreat {};
        tell(hot, ServerMessage::GameAsked { n, seq, question });
    };
    ask(&mut hot, Some(7));
    assert_eq!(hot.battle().unwrap().question(), Some(Question::Retreat));
    // Answered since, as the battle's next events tell: a seat made then is asked nothing.
    let event = GameEvent::Battle {
        event: h3_protocol::wire::Event::RoundStarted { round: 2 },
    };
    events(&mut hot, vec![event]);
    assert_eq!(hot.battle().unwrap().question(), None);
    snapshot_of(&mut hot, 20, Some(&snapshot));
    assert_eq!((hot.began(RED), hot.renewed()), (Some(20), 1));
    ask(&mut hot, None);
    assert!(hot.unseen(RED));
    // Over while the seat was away: none is held, a pass of the seat in hand told so.
    snapshot_of(&mut hot, 30, None);
    assert_eq!((hot.fighting(), hot.renewed()), (None, 2));
    assert!(hot.serve(&mut seat).is_err());
}

#[test]
fn the_battles_of_a_record_told_whole_that_are_over_are_nobody_s() {
    // A record told afresh, or to a client that kept nothing: its battles over are the past's, the one
    // open is held.
    let (mut hot, snapshot) = seated("past");
    events(&mut hot, vec![start(0)]);
    opened(&mut hot, &snapshot);
    let view = hot.seat(RED).unwrap().view.clone().unwrap();
    let ServerMessage::Snapshot { observation, .. } = snapshot else {
        unreachable!()
    };
    let battle = |n| ServerMessage::Snapshot {
        n,
        observation: observation.clone(),
    };
    let told = [
        ServerMessage::GameSnapshot {
            n: 1,
            observation: view,
        },
        ServerMessage::GameEvents {
            n: 2,
            events: vec![start(2)],
        },
        battle(3),
        ServerMessage::GameEvents {
            n: 4,
            events: vec![end(2)],
        },
        battle(5),
        ServerMessage::GameEvents {
            n: 6,
            events: vec![start(6)],
        },
        battle(7),
    ];
    let frames = told.map(|m| Told::Frame(RED, m));
    let afresh = core::iter::once(Told::Afresh(RED)).chain(frames).collect();
    hot.deliver(afresh).unwrap();
    assert_eq!((hot.fights.len(), hot.began(RED)), (1, Some(6)));
    assert_eq!(hot.renewed(), 1);
    // Over since: held for its seat until a view begins after it.
    events(&mut hot, vec![end(6)]);
    assert!(hot.fight_over(RED));
    hot.past(RED);
    assert_eq!(hot.fighting(), None);
}
