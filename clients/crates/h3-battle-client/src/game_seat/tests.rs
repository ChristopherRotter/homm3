use std::path::{Path, PathBuf};

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameSetup};
use h3_protocol::session::game::{
    Clock, CommandBounds, GameOptions, GameOutbound, GameSession, Spectators,
};
use h3_protocol::wire::game::{GameAnswer, GameEvent, GameQuery, GameReject, MapIdentity};
use h3_protocol::wire::{Outcome, WireU64};

use super::*;

/// The player whose battle the element plays.
const PLAYER: PlayerId = PlayerId::new(0);

/// The other human of a battle between two (E24 M5 T6c).
const OTHER: PlayerId = PlayerId::new(1);

/// The repository's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A test host's whole game (E17 M7 T3b2): an adventure replay fixture's game hosted in-process
/// by `h3_protocol::session::game`, as a map client hosts its game, its adventure commands played
/// up to the replay's first battle command; from then the battle's player's side is the seat's,
/// the other side the system actor's (a monster's), which the host plays by the plain choice, or
/// (E24 M5 T6c) the other human's, whose messages the seat is handed too.
pub(crate) struct Host {
    rules: &'static GameRuleset,
    session: GameSession<'static>,
    /// The players whose messages the seat is handed: the first the record's.
    players: Vec<PlayerId>,
    /// Their messages not handed to the seat yet, each with its player, in the order delivered.
    inbox: Vec<(PlayerId, ServerMessage)>,
    /// The game's `BattleEnded` as the player was told it: its message's number and result.
    pub(crate) ended: Option<(u32, Outcome)>,
    /// How many of the seat's commands the game accepted, and refused.
    pub(crate) accepted: usize,
    pub(crate) refused: usize,
    /// How often a battle's screen told it takes its input.
    pub(crate) begun: usize,
    /// Auto Combat's requests the host played (E24 M5 T6d, the original's computer seeing the
    /// whole battle, `h3_battle_ai::choose`, from its own stream), the question it asks once
    /// at the first request, and the answers it got.
    pub(crate) autos: usize,
    ai: h3_kernel::Rng,
    pub(crate) ask_once: bool,
    pub(crate) answers: Vec<bool>,
    /// How many artifacts the beaten hero's owner is told it lost with the battle's end.
    pub(crate) lost: usize,
}

impl Host {
    /// `sea-deck-monster-s1`'s game (a hero's battle with a monster on a ship's deck) at the
    /// replay's first battle command: the battle open for the player.
    pub(crate) fn sea_monster() -> Self {
        Self::at_battle("sea-deck-monster-s1", vec![PLAYER])
    }

    /// `sea-two-boats-s1`'s game (E24 M5 T6c: Red's hero attacking Blue's, both human) at the
    /// replay's first battle command: the battle open for both.
    pub(crate) fn two_boats() -> Self {
        Self::at_battle("sea-two-boats-s1", vec![PLAYER, OTHER])
    }

    /// [`Host::two_boats`] with Red's messages alone (E24 M8 T10): the seat of one human whose
    /// opponent is a human elsewhere, whose turns [`Host::opponent`] plays.
    pub(crate) fn against_a_human() -> Self {
        Self::at_battle("sea-two-boats-s1", vec![PLAYER])
    }

    /// The other human's turn played as from elsewhere, by the original computer's choice (none of
    /// the seat's commands, not counted among them).
    pub(crate) fn opponent(&mut self) {
        let (mut out, autos) = (Vec::new(), self.autos);
        self.play_ai(0, Side::Defender, &mut out);
        self.deliver(&out);
        assert_eq!((self.autos, self.refused), (autos + 1, 0));
        (self.autos, self.accepted) = (autos, self.accepted - 1);
    }

    /// The fixture `name`'s game at its replay's first battle command, `players`' messages kept.
    fn at_battle(name: &str, players: Vec<PlayerId>) -> Self {
        let path = repo().join(format!("fixtures/replays/adventure/{name}.toml"));
        let replay =
            h3_files::adventure::parse_replay(&std::fs::read_to_string(path).unwrap()).unwrap();
        let ids: Vec<String> = (replay.header.packs.iter())
            .map(|(id, _)| id.clone())
            .collect();
        let rules =
            h3_files::adventure::load_rules(&repo().join("packs"), &ids, &replay.header.profile)
                .unwrap();
        // The session borrows its rules for the test's whole run.
        let rules: &'static GameRuleset = Box::leak(Box::new(rules));
        let (bytes, map) = h3_files::adventure::read_map(&repo(), &replay.map.path).unwrap();
        let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
        let setup = GameSetup {
            difficulty: replay.difficulty,
            ..h3_map::import(&raw, rules).unwrap()
        };
        let identity = MapIdentity {
            content_hash: WireU64(map.content_hash),
            import_version: map.import_version,
        };
        let options = GameOptions {
            game: 7,
            checkpoint_every: replay.checkpoint_every,
            record_bytes: usize::MAX,
            clock: Clock::UNLIMITED,
            commands: CommandBounds::NONE,
            spectators: Spectators::NONE,
        };
        let manifest = h3_protocol::map::game::manifest(rules, identity);
        let mut out = Vec::new();
        let session =
            GameSession::start(rules, &setup, replay.seed, manifest, options, &mut out).unwrap();
        let mut host = Self {
            rules,
            session,
            players,
            inbox: Vec::new(),
            ended: None,
            accepted: 0,
            refused: 0,
            autos: 0,
            ai: h3_kernel::Rng::for_stream(replay.seed, h3_kernel::StreamId::AGENT),
            ask_once: false,
            answers: Vec::new(),
            begun: 0,
            lost: 0,
        };
        host.deliver(&out);
        let mut seq = 0;
        for (actor, command) in &replay.commands {
            if matches!(command, h3_game::GameCommand::Battle(_)) {
                break;
            }
            let h3_game::Actor::Player(player) = *actor else {
                panic!("a system command before the battle");
            };
            seq += 1;
            let wire = h3_protocol::map::game::command(command);
            out.clear();
            host.session.play(player, seq, wire, &mut out).unwrap();
            host.deliver(&out);
        }
        host
    }

    /// The player's record's header: what its seat is made with.
    pub(crate) fn header(&self) -> GameRecordHeader {
        self.header_of(PLAYER)
    }

    /// `player`'s record's header.
    fn header_of(&self, player: PlayerId) -> GameRecordHeader {
        GameRecordHeader {
            format: h3_protocol::RECORD_FORMAT_VERSION,
            game: 7,
            player: player.raw(),
            manifest: self.session.manifest().clone(),
            first: 1,
        }
    }

    /// The kept players' frames among `out`, kept for the seat; the player's battle's end noted.
    fn deliver(&mut self, out: &[GameOutbound]) {
        for frame in out.iter().filter(|o| self.players.contains(&o.to)) {
            let message: ServerMessage =
                h3_protocol::codec::decode(frame.frame.as_bytes(), usize::MAX).unwrap();
            if let ServerMessage::GameEvents { events, .. } = &message {
                self.lost += lost_in(events);
            }
            if let ServerMessage::GameEvents { n, events } = &message
                && frame.to == PLAYER
            {
                for event in events {
                    if let GameEvent::BattleEnded { result, .. } = event {
                        self.ended = Some((*n, *result));
                    }
                }
            }
            self.inbox.push((frame.to, message));
        }
    }

    /// The player of the battle side `side`, its battle open: the side's owner (E24 M5 T6c),
    /// else the player.
    fn player_of(&self, side: Side) -> PlayerId {
        let owners = (self.session.state().battle(PLAYER)).map(h3_game::OpenBattle::owners);
        let index = usize::from(side == Side::Defender);
        owners.and_then(|o| o[index]).unwrap_or(PLAYER)
    }

    /// A pass of the host's loop: what the seat sent played as its side's player's and its
    /// queries answered from the battle's state for that side; the system's battle turns played
    /// (the plain choice); the players' messages handed to the seat, the other's as the other's.
    pub(crate) fn serve(&mut self, seat: &mut GameSeat) {
        let mut out = Vec::new();
        for sent in seat.take_outgoing() {
            match sent {
                ToHost::Command { seq, command, side } => {
                    let player = self.player_of(side);
                    match self.session.play(player, seq, command, &mut out) {
                        Ok(()) => self.accepted += 1,
                        Err(_) => self.refused += 1,
                    }
                }
                ToHost::Targets { seq, side } => {
                    let player = self.player_of(side);
                    let answer = self.session.query(player, GameQuery::BattleTargets);
                    let Ok(GameAnswer::BattleTargets { spells, creature }) = answer else {
                        panic!("{answer:?}")
                    };
                    seat.answer(seq, TurnTargets { spells, creature });
                }
                ToHost::Auto { seq, side, .. } => {
                    if core::mem::take(&mut self.ask_once) {
                        seat.ask(seq, Question::Retreat);
                    } else {
                        self.play_ai(seq, side, &mut out);
                    }
                }
                ToHost::Answer { seq, side, ok } => {
                    self.answers.push(ok);
                    self.play_ai(seq, side, &mut out);
                }
                ToHost::Begun => self.begun += 1,
            }
        }
        let width = self.session.manifest().field.width;
        loop {
            let legal: Vec<Command> = (self.session.system_legal().into_iter())
                .filter_map(|c| match c {
                    GameCommand::Battle { command } => Some(command),
                    _ => None,
                })
                .collect();
            let Some(command) = crate::connect::plain(&legal, Seat::Defender, width) else {
                break;
            };
            self.session
                .system(GameCommand::Battle { command }, &mut out)
                .unwrap();
        }
        self.deliver(&out);
        for (to, message) in self.inbox.drain(..) {
            if to == PLAYER {
                seat.receive(&message);
            } else {
                seat.receive_other(&message);
            }
        }
    }

    /// The original computer's command for the battle side `side`'s turn played as its player's
    /// with the number `seq` (E24 M5 T6d: a host playing a human's side under Auto Combat).
    fn play_ai(&mut self, seq: u32, side: Side, out: &mut Vec<GameOutbound>) {
        let player = self.player_of(side);
        let choice = {
            let state = self.session.state();
            let battle = state.battle(player).unwrap();
            let side = battle.side_of(player).unwrap();
            h3_battle_ai::choose(battle.state(), self.rules.battle(), side, &mut self.ai)
        };
        let command = GameCommand::Battle {
            command: h3_protocol::map::command(choice),
        };
        match self.session.play(player, seq, command, out) {
            Ok(()) => (self.accepted, self.autos) = (self.accepted + 1, self.autos + 1),
            Err(_) => self.refused += 1,
        }
    }

    /// `player`'s record as the game kept it, read by `h3_view::game_record`.
    fn battles_of(&self, player: PlayerId) -> Vec<GameBattle> {
        let text = self.session.record(player).unwrap();
        h3_view::game_record::parse(&text).unwrap().battles()
    }

    /// The player's record as the game kept it, read by `h3_view::game_record`.
    pub(crate) fn battles(&self) -> Vec<GameBattle> {
        self.battles_of(PLAYER)
    }
}

#[test]
fn a_host_s_game_s_battle_is_played_through_the_seat_to_its_end() {
    // E17 M7 T3b2: the seat follows the battle the host's game opens for its player, asks the
    // host for the turn's targets before it gives the turn, sends the player's commands (here
    // the plain choice of each turn, as a test's player), and its record grows as the game's
    // record shows the battle to the player: the same, message for message, to its end.
    let mut host = Host::sea_monster();
    let mut seat = GameSeat::new(&host.header());
    assert!(!seat.opened());
    assert_eq!((seat.seat(), seat.in_game()), (Seat::Spectator, None));
    assert!(seat.send(Command::Wait {}).is_err());
    host.serve(&mut seat);
    assert!(seat.opened());
    assert_eq!(seat.seat(), Seat::Attacker);
    // The turn waits for its question's answer, which the next pass brings.
    assert_eq!(seat.poll(0), Ok(true));
    assert_eq!(seat.poll(0), Ok(false));
    assert!(seat.turn().is_none());
    let width = host.session.manifest().field.width;
    let mut refused_once = false;
    for _ in 0..500 {
        host.serve(&mut seat);
        seat.poll(0).unwrap();
        if seat.over() {
            break;
        }
        let Some((legal, _)) = seat.turn() else {
            continue;
        };
        let command = crate::connect::plain(legal, Seat::Attacker, width).unwrap();
        seat.send(command).unwrap();
        assert!(seat.turn().is_none());
        if !refused_once {
            // A refusal the battle's record holds nothing of (another code than the battle's)
            // frees the turn too; the host never saw the command.
            refused_once = true;
            let Some(ToHost::Command { seq, .. }) = seat.take_outgoing().pop() else {
                panic!("no command sent");
            };
            seat.receive(&ServerMessage::GameRejected {
                n: 0,
                seq,
                code: GameReject::NoBattle {},
            });
            assert!(seat.turn().is_some());
            seat.send(command).unwrap();
        }
    }
    assert!(seat.over(), "the battle did not end");
    assert!(host.accepted > 1 && host.refused == 0);
    let (n, result) = host.ended.unwrap();
    assert_eq!(seat.in_game().and_then(|at| at.ended), Some((n, result)));
    assert_eq!(seat.turn(), None);
    // An answer to no query of the turn's is dropped.
    let before = seat.targets.clone();
    let stray = TurnTargets {
        spells: Vec::new(),
        creature: vec![Target::Hex { hex: 200 }],
    };
    seat.answer(9_999, stray);
    assert_eq!(seat.targets, before);
    let battles = host.battles();
    assert_eq!(battles.len(), 1);
    assert_eq!(seat.record(), Some(&battles[0].record));
    assert_eq!(seat.in_game(), Some(battles[0].at));
}

#[test]
fn a_seat_follows_the_battle_opened_last_and_once_loaded_stays_on_it() {
    // E17 M7 T4 (R3-3, *provisional*): a seat handed a game's messages from its start follows the
    // last battle that opened in them, the battles done before it not kept; loaded, it stays on
    // its battle, reading up to its last snapshot right after its end and no later battle.
    let host = Host::sea_monster();
    let observation = (host.inbox.iter())
        .find_map(|(_, m)| match m {
            ServerMessage::Snapshot { observation, .. } => Some(observation.clone()),
            _ => None,
        })
        .unwrap();
    let tile = h3_protocol::wire::game::Pos {
        x: 1,
        y: 2,
        level: 0,
    };
    let result = Outcome::Victory {
        side: Side::Attacker,
    };
    let started = |n, hero| ServerMessage::GameEvents {
        n,
        events: vec![GameEvent::BattleStarted {
            heroes: [Some(hero), None],
            tile,
            hidden: false,
        }],
    };
    let snapshot = |n| ServerMessage::Snapshot {
        n,
        observation: observation.clone(),
    };
    let ended = |n| ServerMessage::GameEvents {
        n,
        events: vec![GameEvent::BattleEnded {
            heroes: [Some(1), None],
            result,
        }],
    };
    // Fed from the game's start: the second battle's, the first gone.
    let mut seat = GameSeat::new(&host.header());
    for message in [
        started(1, 1),
        snapshot(2),
        ended(3),
        started(4, 2),
        snapshot(5),
    ] {
        seat.receive(&message);
    }
    assert!(seat.opened());
    assert_eq!(
        seat.in_game().map(|at| (at.heroes, at.opened)),
        Some(([Some(2), None], 5))
    );
    assert_eq!(seat.record().map(|r| r.messages.len()), Some(1));
    assert_eq!((seat.battles.opened(), seat.battles.get(0)), (2, None));
    // Loaded at its opening, it keeps the first: its end, its last snapshot, then no more.
    let mut seat = GameSeat::new(&host.header());
    seat.receive(&started(1, 1));
    seat.receive(&snapshot(2));
    seat.follow();
    for message in [ended(3), snapshot(4), started(5, 2), snapshot(6)] {
        seat.receive(&message);
    }
    assert!(seat.over());
    assert_eq!(
        seat.in_game().map(|at| (at.heroes, at.ended)),
        Some(([Some(1), None], Some((3, result))))
    );
    assert_eq!(seat.record().and_then(Record::ended), Some(&observation));
    assert_eq!(seat.battles.opened(), 1);
}

#[test]
fn a_host_s_window_plays_its_game_s_battle_live_and_gets_its_outcome() {
    // E17 M7 T3b2: the element over the seat (`Ground::load_game`), its human side the player's
    // pressed by the unattended presses (the seat's plain choice), the host's game the other
    // side and the answers; the result window at the battle's end, its OK closing the screen,
    // the outcome the game told handed back with where the battle stands in the game.
    let Some(source) = crate::battle::tests::staged("seq-end.toml", [false, false]) else {
        return;
    };
    let mut host = Host::sea_monster();
    let mut seat = GameSeat::new(&host.header());
    assert!(
        crate::battle::Ground::load_game(&source, seat.clone())
            .unwrap_err()
            .contains("not opened")
    );
    host.serve(&mut seat);
    // E17 M7 T4 (R3-7): the game's packs absent here are refused, as a server's game's.
    let empty = std::env::temp_dir().join(format!("h3-view-no-packs-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    let absent = crate::battle::Source {
        packs: empty.clone(),
        ..source.clone()
    };
    let refused = crate::battle::Ground::load_game(&absent, seat.clone()).unwrap_err();
    assert!(refused.contains("packs do not compile"), "{refused}");
    std::fs::remove_dir(&empty).unwrap();
    let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
    assert_eq!(ground.content(), Some(h3_view::remote::Content::Same));
    assert!(ground.game_seat().is_some() && ground.online().is_none());
    let serve = || host.serve(&mut ground.game_seat().unwrap().borrow_mut());
    let (hosted, shown) = crate::window::tests::hosted_to_close_with(&ground, &source, serve);
    assert!(shown > 1);
    let (n, result) = host.ended.unwrap();
    assert_eq!(hosted.outcome(), Some(result));
    assert_eq!(ground.in_game().and_then(|at| at.ended), Some((n, result)));
    assert!(host.accepted > 1 && host.refused == 0);
}

#[test]
fn a_battle_loaded_once_plays_from_another_seat_of_the_same_battle() {
    // E24 M5 T12b (the map-client lane's, `cross-lane`): a host's battle loaded for its first
    // frame (`Ground::load_game`) plays from a fresh seat of the same battle (`Ground::reseat`)
    // to its end, as one loaded from that seat; a seat not opened, a seat on another battle and
    // a battle not loaded from a seat are refused, the ground unchanged.
    let Some(source) = crate::battle::tests::staged("seq-end.toml", [false, false]) else {
        return;
    };
    let mut host = Host::sea_monster();
    let mut first = GameSeat::new(&host.header());
    host.serve(&mut first);
    // A seat of the same battle, as a host makes another from the game's record.
    let fresh = first.clone();
    let mut ground = crate::battle::Ground::load_game(&source, first).unwrap();
    let unopened = GameSeat::new(&host.header());
    assert!(ground.reseat(unopened).unwrap_err().contains("not opened"));
    let mut boats = Host::two_boats();
    let mut other = GameSeat::new(&boats.header());
    boats.serve(&mut other);
    assert!(ground.reseat(other).unwrap_err().contains("another battle"));
    ground.reseat(fresh).unwrap();
    // Its sound decoded ahead (`Prepared::library`), the host's tracks left to it.
    let prepared = crate::window::Prepared::new(&ground).unwrap();
    let mut lines = Vec::new();
    let all = |_: &str| true;
    let library = prepared
        .library((&source.install, source.seed), &all, &mut lines)
        .unwrap();
    assert!(
        library.describe().contains("music kept"),
        "{}",
        library.describe()
    );
    drop(prepared);
    let serve = || host.serve(&mut ground.game_seat().unwrap().borrow_mut());
    let (hosted, shown) = crate::window::tests::hosted_to_close_with(&ground, &source, serve);
    assert!(shown > 1);
    let (_, result) = host.ended.unwrap();
    assert_eq!(hosted.outcome(), Some(result));
    assert!(host.accepted > 1 && host.refused == 0);
    // A battle not loaded from a seat (a scenario's).
    let mut here = crate::battle::Ground::load(&source).unwrap();
    let mut seat = GameSeat::new(&Host::sea_monster().header());
    Host::sea_monster().serve(&mut seat);
    assert!(
        here.reseat(seat)
            .unwrap_err()
            .contains("not a whole game's")
    );
}

#[test]
fn a_seat_over_both_humans_plays_each_side_s_turns() {
    // E24 M5 T6c (CLT-STUB-5): Red's hero attacking Blue's, both the host's humans: one seat over
    // both sides, the record shown Red's with Blue's turns, acceptances and refusals read in their
    // place; each turn sent and asked as its side's player's (the host plays it so), its own
    // view the acting side's opening; both sides human here; the record's events Red's.
    let mut host = Host::two_boats();
    // A seat of one player reads no other's messages.
    let mut one = GameSeat::new(&host.header());
    one.receive_other(&host.inbox[0].1);
    assert!(one.other.is_none() && !one.opened());
    let mut seat = GameSeat::both(&host.header(), &host.header_of(OTHER));
    host.serve(&mut seat);
    assert!(seat.opened());
    assert_eq!(seat.seat(), Seat::Attacker);
    assert_eq!(seat.humans(), [true, true]);
    assert_eq!(one.humans(), [true, false]);
    let width = host.session.manifest().field.width;
    let mut sides = [0, 0];
    for _ in 0..500 {
        host.serve(&mut seat);
        seat.poll(0).unwrap();
        if seat.over() {
            break;
        }
        // The turn's question goes out for its side.
        let acting = seat.acting();
        let side = if acting == Seat::Defender {
            Side::Defender
        } else {
            Side::Attacker
        };
        assert!(
            (seat.outgoing.iter())
                .all(|o| matches!(o, ToHost::Targets { side: s, .. } if *s == side))
        );
        let Some((legal, _)) = seat.turn() else {
            continue;
        };
        // The other human's turn: its own opening; the player's: the record's.
        let opening = seat.turn_opening().map(|o| o.viewer);
        let other = acting == Seat::Defender;
        assert_eq!(opening, other.then_some(Side::Defender));
        let command = crate::connect::plain(legal, acting, width).unwrap();
        seat.send(command).unwrap();
        assert!(
            matches!(seat.outgoing.last(), Some(ToHost::Command { side: s, .. }) if *s == side)
        );
        sides[usize::from(other)] += 1;
    }
    assert!(seat.over(), "the battle did not end");
    assert!(sides[0] > 0 && sides[1] > 0, "{sides:?}");
    assert_eq!(
        (host.accepted, host.refused),
        (sides[0] + sides[1], 0),
        "{sides:?}"
    );
    let (reds, blues) = (host.battles(), host.battles_of(OTHER));
    let record = seat.record().unwrap();
    assert_eq!(record.header, reds[0].record.header);
    assert!(record.events().eq(reds[0].record.events()));
    let count =
        |r: &Record, f: fn(&ServerMessage) -> bool| r.messages.iter().filter(|m| f(m)).count();
    let turn = |m: &ServerMessage| matches!(m, ServerMessage::YourTurn { .. });
    let accepted = |m: &ServerMessage| matches!(m, ServerMessage::Accepted { .. });
    for f in [turn, accepted] {
        assert_eq!(
            count(record, f),
            count(&reds[0].record, f) + count(&blues[0].record, f)
        );
    }
    assert_eq!(seat.in_game(), Some(reds[0].at));
    assert_eq!((seat.turn(), seat.turn_opening()), (None, None));
}

#[test]
fn a_hosted_battle_asks_the_assemblies_before_its_result_window() {
    // E24 design-m6 §6.48 over a synthetic installation: at the battle's end the host asks two
    // combinations; each box over the battle, the first answered no by Escape, the second yes by
    // Enter, the result window only then, its tune held till then.
    use crate::boxes::Asked;
    use h3_sdl::{Event, Key};
    let source = crate::battle::tests::synthetic(("asks", "seq-end.toml"), [false, false], &[]);
    let mut host = Host::sea_monster();
    let mut seat = GameSeat::new(&host.header());
    host.serve(&mut seat);
    let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
    let seat = ground.game_seat().unwrap();
    let clock = std::cell::Cell::new(0_u64);
    let ticks = || clock.get();
    let width = host.session.manifest().field.width;
    let mut hosted = crate::window::tests::attended(&ground, &source, &ticks);
    let mut given = false;
    for _ in 0..20_000 {
        host.serve(&mut seat.borrow_mut());
        if seat.borrow().over() && !given {
            given = true;
            seat.borrow_mut().assemble([131, 137]);
        }
        crate::window::tests::pass(&mut hosted, &ticks, &[]);
        if hosted.battle().message_open() {
            break;
        }
        let legal = {
            let seat = seat.borrow();
            seat.turn().map(|(legal, _)| legal.to_vec())
        };
        if let Some(legal) = legal {
            let command = crate::connect::plain(&legal, seat.borrow().acting(), width).unwrap();
            seat.borrow_mut().send(command).unwrap();
        }
        clock.set(clock.get() + 100_000_000);
    }
    assert!(given);
    // The host told once that the screen takes its input (E24 M8, design-m8 §8.68).
    assert_eq!(host.begun, 1);
    let asked = |hosted: &crate::window::Hosted<'_>| hosted.battle().message_asked();
    assert_eq!(asked(&hosted), Some(Asked::Assemble(131)));
    assert!(hosted.battle().assembling());
    for (key, next) in [
        (Key::Escape, Asked::Assemble(137)),
        (Key::Return, Asked::Result),
    ] {
        clock.set(clock.get() + 5_000_000_000);
        crate::window::tests::pass(&mut hosted, &ticks, &[Event::Key(key), Event::KeyUp(key)]);
        assert_eq!(asked(&hosted), Some(next));
    }
    assert!(!hosted.battle().assembling());
    let answers = seat.borrow_mut().take_assembled();
    assert_eq!(answers, [(131, false), (137, true)]);
    assert_eq!(hosted.battle().boxes_opened(), 3);
    let key = Key::Return;
    crate::window::tests::pass(&mut hosted, &ticks, &[Event::Key(key), Event::KeyUp(key)]);
    assert!(hosted.closed());
}

/// How many artifacts `events` tell a hero's owner it lost after a battle's end in them (a war
/// machine destroyed in the battle too: the fixtures' heroes lose none).
fn lost_in(events: &[GameEvent]) -> usize {
    use h3_protocol::wire::game::HeroChange;
    let end = events
        .iter()
        .position(|e| matches!(e, GameEvent::BattleEnded { .. }));
    events[end.unwrap_or(events.len())..]
        .iter()
        .filter(|e| {
            matches!(
                e,
                GameEvent::HeroChanged {
                    change: HeroChange::RemoveArtifact { .. },
                    ..
                }
            )
        })
        .count()
}

#[test]
fn a_hosted_battle_s_captured_artifacts_follow_its_result_window() {
    // E17 M6 T5e over a synthetic installation: the beaten hero of the two boats carries more than
    // eight times eight artifacts, which its owner is told it lost; the winner sees them eight a box
    // after the result window. Against a monster nothing is taken: the window alone.
    let source = crate::battle::tests::synthetic(("spoils", "seq-end.toml"), [false, false], &[]);
    for heroes in [true, false] {
        let (mut host, mut seat) = if heroes {
            let host = Host::two_boats();
            let seat = GameSeat::both(&host.header(), &host.header_of(OTHER));
            (host, seat)
        } else {
            let host = Host::sea_monster();
            let seat = GameSeat::new(&host.header());
            (host, seat)
        };
        host.serve(&mut seat);
        let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
        let serve = || host.serve(&mut ground.game_seat().unwrap().borrow_mut());
        let (hosted, _) = crate::window::tests::hosted_to_close_with(&ground, &source, serve);
        let seat = ground.game_seat().unwrap().borrow();
        let taken = seat.captured().len();
        assert_eq!(taken > 64, heroes);
        if heroes {
            assert_eq!(taken, host.lost);
        }
        let boxes = 1 + u32::try_from(taken.div_ceil(8)).unwrap();
        assert_eq!(hosted.battle().boxes_opened(), boxes);
    }
}

#[test]
fn a_seat_tells_what_the_winning_human_s_hero_captured() {
    // E17 M6 T5e: each owner is told its own hero's gains alone, so a seat over both humans finds the
    // defender's in the other's record; a seat of one player its own.
    let host = Host::two_boats();
    let observation = (host.inbox.iter())
        .find_map(|(_, m)| match m {
            ServerMessage::Snapshot { observation, .. } => Some(observation.clone()),
            _ => None,
        })
        .unwrap();
    let heroes = [Some(1), Some(2)];
    let gained = |player, hero| GameEvent::HeroChanged {
        player,
        hero,
        change: h3_protocol::wire::game::HeroChange::AddArtifact {
            artifact: h3_protocol::wire::game::Artifact {
                artifact: 7,
                spell: None,
            },
        },
    };
    for (side, player, hero) in [(Side::Attacker, 0, 1), (Side::Defender, 1, 2)] {
        let battle = |told: bool| {
            let tile = h3_protocol::wire::game::Pos {
                x: 1,
                y: 2,
                level: 0,
            };
            let mut end = vec![GameEvent::BattleEnded {
                heroes,
                result: Outcome::Victory { side },
            }];
            end.extend(told.then(|| gained(player, hero)));
            [
                ServerMessage::GameEvents {
                    n: 1,
                    events: vec![GameEvent::BattleStarted {
                        heroes,
                        tile,
                        hidden: false,
                    }],
                },
                ServerMessage::Snapshot {
                    n: 2,
                    observation: observation.clone(),
                },
                ServerMessage::GameEvents { n: 3, events: end },
            ]
        };
        let mut seat = GameSeat::both(&host.header(), &host.header_of(OTHER));
        assert!(seat.captured().is_empty());
        for message in battle(side == Side::Attacker) {
            seat.receive(&message);
        }
        for message in battle(side == Side::Defender) {
            seat.receive_other(&message);
        }
        assert_eq!(seat.captured(), [7]);
        let mut loser = GameSeat::new(&host.header());
        for message in battle(false) {
            loser.receive(&message);
        }
        assert!(loser.captured().is_empty());
    }
}

#[test]
fn a_host_s_window_plays_two_humans_battle_through_one_seat() {
    // E24 M5 T6c: the element over a seat over both humans (`Ground::load_game`): both sides
    // human here, each pressed by the unattended presses (the acting side's plain choice); the
    // result window at the end, its OK closing the screen, the outcome the game told.
    let Some(source) = crate::battle::tests::staged("seq-end.toml", [false, false]) else {
        return;
    };
    let mut host = Host::two_boats();
    let mut seat = GameSeat::both(&host.header(), &host.header_of(OTHER));
    host.serve(&mut seat);
    let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
    assert_eq!(ground.humans, [true, true]);
    let serve = || host.serve(&mut ground.game_seat().unwrap().borrow_mut());
    let (hosted, shown) = crate::window::tests::hosted_to_close_with(&ground, &source, serve);
    assert!(shown > 1);
    let (n, result) = host.ended.unwrap();
    assert_eq!(hosted.outcome(), Some(result));
    assert_eq!(ground.in_game().and_then(|at| at.ended), Some((n, result)));
    assert!(host.accepted > 1 && host.refused == 0);
}

#[test]
fn a_seat_s_auto_combat_is_played_by_its_host_and_its_question_answered() {
    // E24 M5 T6d (CLT-STUB-4): a seat of one human takes Auto Combat; each turn it hands over is
    // a request the host answers with the computer's command played as the player's (its number
    // echoed, the turn freed), or with Auto Combat's question for the human, whose answer goes
    // back the same way. Played so to its end, the seat sent no command of its own; its record
    // is the game's.
    let mut host = Host::sea_monster();
    host.ask_once = true;
    let mut seat = GameSeat::new(&host.header());
    assert!(seat.takes_auto() && seat.question().is_none());
    // No battle open yet: no request; no question: no answer.
    assert!(seat.auto(false).is_err());
    assert!(seat.reply(true).is_err());
    host.serve(&mut seat);
    let (mut asked, mut sent) = (0, 0);
    for _ in 0..500 {
        host.serve(&mut seat);
        seat.poll(0).unwrap();
        if seat.over() {
            break;
        }
        if seat.question().is_some() {
            assert_eq!(seat.question(), Some(Question::Retreat));
            assert!(seat.turn().is_none());
            asked += 1;
            seat.reply(false).unwrap();
            assert!(seat.question().is_none());
            continue;
        }
        if seat.turn().is_some() {
            seat.auto(sent == 0).unwrap();
            sent += 1;
            assert!(seat.turn().is_none());
            // An answer for another request is dropped.
            seat.ask(9_999, Question::Retreat);
            assert!(seat.question().is_none());
        }
    }
    assert!(seat.over(), "the battle did not end");
    assert_eq!((asked, host.answers.as_slice()), (1, &[false][..]));
    assert!(host.autos > 1 && host.autos == host.accepted && host.refused == 0);
    assert_eq!(host.autos, sent);
    let battles = host.battles();
    assert_eq!(seat.record(), Some(&battles[0].record));
    // A seat that takes the battle up with the question open (E24 M8 T8a): asked it, its answer goes
    // to the host; nothing where a request of its own waits.
    let mut again = Host::sea_monster();
    let mut late = GameSeat::new(&again.header());
    again.serve(&mut late);
    late.ask_again(Question::Offer { price: 100 });
    late.ask_again(Question::Retreat);
    assert_eq!(late.question(), Some(Question::Offer { price: 100 }));
    assert!(late.turn().is_none());
    late.reply(false).unwrap();
    late.ask_again(Question::Retreat);
    assert!(late.question().is_none());
    let sent = late.take_outgoing();
    assert!(
        matches!(sent.last(), Some(ToHost::Answer { ok: false, .. })),
        "{sent:?}"
    );
    // A seat over both humans takes none (the original's switch disabled, 0x46BB40).
    let both = GameSeat::both(&host.header(), &host.header_of(OTHER));
    assert!(!both.takes_auto());
}

#[test]
fn a_host_s_window_plays_its_human_s_side_under_auto_combat() {
    // E24 M5 T6d: the element over a seat of one human; the unattended presses switch Auto
    // Combat on at the human's first turn (its button enabled now) and stop it two commands
    // later: the turns between are the host's, the rest the presses'; the battle to its closed
    // result window.
    let Some(source) = crate::battle::tests::staged("seq-end.toml", [false, false]) else {
        return;
    };
    let mut host = Host::sea_monster();
    let mut seat = GameSeat::new(&host.header());
    host.serve(&mut seat);
    let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
    let serve = || host.serve(&mut ground.game_seat().unwrap().borrow_mut());
    let presses = crate::window::Presses {
        auto: Some(1),
        close_result: true,
        ..crate::window::Presses::default()
    };
    let (hosted, shown) =
        crate::window::tests::hosted_to_close_pressed(&ground, &source, presses, serve);
    assert!(shown > 1);
    let (_, result) = host.ended.unwrap();
    assert_eq!(hosted.outcome(), Some(result));
    assert!(host.autos >= 1 && host.accepted > host.autos && host.refused == 0);
}

#[test]
fn a_host_s_seat_s_battle_hands_auto_combat_s_turns_over_until_a_press() {
    // E24 M5 T6d (design §5.36 of E24): the battle over a host's seat of one human. Auto
    // Combat's button is enabled on the human's turn; switched on, the turn waiting and each
    // later turn of the human's go to the host as they start (the seat sends no command of its
    // own, the mouse takes none), to the battle's end; a press stops it at the next turn, which
    // then waits for the human, nothing more handed over.
    use h3_view::panel::AUTO_COMBAT;
    let Some(source) = crate::battle::tests::staged("seq-end.toml", [false, false]) else {
        return;
    };
    for press in [false, true] {
        let mut host = Host::sea_monster();
        let mut seat = GameSeat::new(&host.header());
        host.serve(&mut seat);
        let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
        let mut battle = crate::battle::Battle::new(&ground).unwrap();
        // A host's pass and the battle's at the timeline's end (each action played out at once).
        let pass = |battle: &mut crate::battle::Battle<'_>, host: &mut Host| {
            host.serve(&mut ground.game_seat().unwrap().borrow_mut());
            let at = battle.timeline().end;
            battle.poll(at, 0).unwrap();
            battle.timeline().end
        };
        let mut at = 0;
        for _ in 0..50 {
            if battle.takes(at) {
                break;
            }
            at = pass(&mut battle, &mut host);
        }
        assert!(battle.takes(at) && battle.enabled(at, AUTO_COMBAT));
        assert!(battle.switch_auto(at).unwrap());
        assert!(!battle.takes(at) && battle.auto_on());
        let mut stopped = None;
        for _ in 0..200 {
            at = pass(&mut battle, &mut host);
            if !battle.waiting() && !battle.playing() {
                break;
            }
            if press && host.autos == 1 && stopped.is_none() {
                // Pressed during the action before the human's next turn.
                stopped = battle.stop_auto(at - 1);
                assert!(stopped.is_some());
            }
            if stopped.is_some() && battle.takes(at) {
                break;
            }
            assert!(
                !battle.takes(at),
                "a turn of the human's under Auto Combat waits"
            );
        }
        assert_eq!(host.accepted, host.autos);
        if !press {
            // Played to its end by the host: the switch's turn and a later one.
            assert!(host.autos > 1 && host.ended.is_some());
            assert!(!battle.waiting() && !battle.playing());
            continue;
        }
        let autos = host.autos;
        for _ in 0..5 {
            at = pass(&mut battle, &mut host);
        }
        assert!(battle.takes(at) && !battle.auto_on());
        assert_eq!((autos, host.autos, host.ended), (1, 1, None));
    }
}

#[test]
fn the_options_and_auto_combat_are_the_player_s_while_a_human_elsewhere_acts() {
    // E24 M8 T10 (MCL-Q178 (b)): Red's seat against Blue, a human elsewhere (a network battle). On
    // Blue's turn the panel leaves the options and Auto Combat enabled and dims the other five;
    // the options open by O and by their button, Blue's action waiting behind the dialog; Auto
    // Combat switched on there hands Red's next stack over, switched off there by its key, its
    // button or any other key leaves Red's next stack to the player; the chat's edit takes its
    // keys there with Auto Combat on.
    use crate::window::Hosted;
    use crate::window::tests::{attended, pass, told};
    use h3_sdl::{Event, Key};
    use h3_view::panel::{AUTO_COMBAT, BUTTONS, OPTIONS};
    let Some(source) = crate::battle::tests::staged("seq-end.toml", [false, false]) else {
        return;
    };
    let host = std::cell::RefCell::new(Host::against_a_human());
    let mut seat = GameSeat::new(&host.borrow().header());
    host.borrow_mut().serve(&mut seat);
    let ground = crate::battle::Ground::load_game(&source, seat).unwrap();
    let clock = std::cell::Cell::new(0_u64);
    let ticks = || clock.get();
    let mut hosted = attended(&ground, &source, &ticks);
    let step = |hosted: &mut Hosted<'_>, events: &[Event]| {
        host.borrow_mut()
            .serve(&mut ground.game_seat().unwrap().borrow_mut());
        pass(hosted, &ticks, events);
        let at = hosted.ms(clock.get());
        clock.set(clock.get() + 50_000_000);
        at
    };
    let stroke = |key| [Event::Key(key), Event::KeyUp(key)];
    // Passes until Blue's turn waits for him, Red's own turns defended.
    let to_blue = |hosted: &mut Hosted<'_>| {
        for _ in 0..4_000 {
            let at = step(hosted, &[]);
            let battle = hosted.battle();
            if battle.away_at(at) && battle.takes_keys(at) {
                return at;
            }
            if battle.takes(at) {
                step(hosted, &stroke(Key::D));
            }
        }
        panic!("Blue's turn never came");
    };
    // Passes until Red's turn waits for the player, or his stack was handed over (`autos`).
    let to_red = |hosted: &mut Hosted<'_>, autos: usize| {
        for _ in 0..4_000 {
            let at = step(hosted, &[]);
            if hosted.battle().takes(at) {
                return true;
            }
            if hosted.battle().away_at(at) && hosted.battle().takes_keys(at) {
                // His stack's turn passed under Auto Combat, or Blue acts again.
                if host.borrow().autos > autos {
                    return false;
                }
                host.borrow_mut().opponent();
            }
        }
        panic!("Red's turn never came");
    };
    let click = |hosted: &Hosted<'_>, at: u32, id: u16| {
        let panel = hosted.battle().panel_at(at);
        let on = |p: &[i32; 2]| panel.button_at(*p) == Some(id);
        let mut points = (556..600).flat_map(|y| (0..800).map(move |x| [x, y]));
        let [x, y] = points.find(on).unwrap();
        let press = |down| Event::Click { down, at: (x, y) };
        [Event::Pointer(Some((x, y))), press(true), press(false)]
    };
    let mut at = to_blue(&mut hosted);
    let live = |hosted: &Hosted<'_>, at| BUTTONS.map(|id| hosted.battle().enabled(at, id));
    assert_eq!(
        live(&hosted, at),
        BUTTONS.map(|id| [OPTIONS, AUTO_COMBAT].contains(&id))
    );
    // The five others take neither their keys nor a press.
    for key in [Key::D, Key::W, Key::S, Key::R, Key::C] {
        step(&mut hosted, &stroke(key));
        assert!(!hosted.battle().message_open() && !hosted.battle().book_open());
    }
    // The options by O: Blue's action comes once they closed.
    step(&mut hosted, &stroke(Key::O));
    assert!(hosted.battle().options_open());
    host.borrow_mut().opponent();
    let end = hosted.battle().timeline().end;
    for _ in 0..20 {
        step(&mut hosted, &[]);
    }
    assert_eq!(hosted.battle().timeline().end, end);
    step(&mut hosted, &stroke(Key::Return));
    assert!(!hosted.battle().options_open());
    step(&mut hosted, &[]);
    assert!(hosted.battle().timeline().end > end);
    // By their button.
    at = to_blue(&mut hosted);
    let press = click(&hosted, at, OPTIONS);
    step(&mut hosted, &press);
    assert!(hosted.battle().options_open());
    step(&mut hosted, &stroke(Key::Return));
    // On by A, off by the button, by A and by any other key (not the chat's), each time Red's next
    // stack the player's; on, it is handed over. The button shows it in the same pass.
    let button = |hosted: &Hosted<'_>| {
        let screen = &hosted.shown().unwrap().screen;
        screen.cut([156, 561, 204, 597]).unwrap().pixels().to_vec()
    };
    let off = [
        click(&hosted, at, AUTO_COMBAT).to_vec(),
        stroke(Key::A).to_vec(),
        stroke(Key::Space).to_vec(),
    ];
    for off in &off {
        let unselected = button(&hosted);
        step(&mut hosted, &stroke(Key::A));
        assert!(hosted.battle().auto_on() && button(&hosted) != unselected);
        step(&mut hosted, off);
        assert!(!hosted.battle().auto_on() && button(&hosted) == unselected);
        let autos = host.borrow().autos;
        host.borrow_mut().opponent();
        assert!(to_red(&mut hosted, autos + 1), "handed over");
        to_blue(&mut hosted);
    }
    at = hosted.ms(clock.get());
    let on = click(&hosted, at, AUTO_COMBAT);
    step(&mut hosted, &on);
    assert!(hosted.battle().auto_on());
    host.borrow_mut().opponent();
    let autos = host.borrow().autos;
    assert!(!to_red(&mut hosted, autos), "the player's");
    // A line typed on Blue's turn leaves it on; on Red's stack under it a letter stops it and is
    // none of the line.
    told(
        &mut hosted,
        &ticks,
        |h| h.chat(Vec::new()),
        &stroke(Key::Tab),
    );
    assert!(hosted.typing() && hosted.battle().auto_on());
    told(&mut hosted, &ticks, |h| h.typed('a'), &stroke(Key::A));
    assert!(hosted.battle().auto_on());
}
