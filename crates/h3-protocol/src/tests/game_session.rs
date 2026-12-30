//! The whole game's session (E16 M5 T5a, T5b): the golden adventure replays run through it, each
//! command applied as its actor's, each player's messages checked against an engine run beside
//! it (the order, the numbers, the events, a battle's last view, what each newly sees, the
//! battles' snapshots, the turns); a rejected command
//! changes nothing and is told to its player alone. The journal is the replay's commands and
//! checkpoints, its entries restore the game at any point, a journal that is not its re-run
//! restores nothing; each player's record is its header and every frame it was sent.

use std::string::String;
use std::vec;
use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{
    Actor, BitGrid, GameRuleset, GameSetup, GameState, OpenBattle, Sink, Viewer, apply,
    legal_commands,
};

use super::game::RULES;
use super::game_fold::{golden, met_told, one};
use crate::RECORD_FORMAT_VERSION;
use crate::codec;
use crate::map;
use crate::map::game::{command, ended, events, manifest, observe};
use crate::session::game::{
    GameEntry, GameJournal, GameOptions, GameOutbound, GameRestoreError, GameSession,
};
use crate::wire::game::*;
use crate::wire::{ServerMessage, WireU64};

/// A map's identity for the manifest (the session only carries it).
pub(super) const MAP: MapIdentity = MapIdentity {
    content_hash: WireU64(7),
    import_version: 1,
};

/// The options of a test's game: every record unbounded.
pub(super) const fn options(checkpoint_every: u32) -> GameOptions {
    GameOptions {
        game: 9,
        checkpoint_every,
        record_bytes: usize::MAX,
        clock: crate::session::game::Clock::UNLIMITED,
        // The server's bounds (E16 M5 T18): no golden replay meets them.
        commands: crate::session::game::CommandBounds::DEFAULT,
        spectators: crate::session::game::Spectators::NONE,
    }
}

/// The engine's events and the battles a command ended, as they ended (`Sink::battle_ended`).
#[derive(Default)]
struct Kept {
    events: Vec<h3_game::GameEvent>,
    ended: Vec<OpenBattle>,
}

impl Sink for Kept {
    fn emit(&mut self, event: h3_game::GameEvent) {
        self.events.push(event);
    }

    fn battle_ended(&mut self, battle: &OpenBattle) {
        self.ended.push(battle.clone());
    }
}

/// Each player's frames in `out`, in order, appended to `frames`.
fn frames(out: &[GameOutbound], frames: &mut [Vec<String>]) {
    for o in out {
        frames[o.to.index()].push(o.frame.clone());
    }
}

/// The record of a game's `player` that holds `lines` from number `first` on.
fn record(session: &GameSession<'_>, player: PlayerId, first: u32, lines: &[String]) -> String {
    let header = GameRecordHeader {
        format: RECORD_FORMAT_VERSION,
        game: 9,
        player: player.raw(),
        manifest: session.manifest().clone(),
        first,
    };
    let mut record = codec::encode_text(&header);
    for line in lines {
        record.push('\n');
        record.push_str(line);
    }
    record
}

/// Checks what a game's start (`start`) or restore told each player in `out` against the
/// engine's state `state`: its snapshot, at the start what the first group's turn start told
/// inside the build as the player may see it, in one `GameStartEvents` if any (E16 M5 T11; whole
/// since E09 T92a, v143; a restore tells none), then its turn if it may act. Returns each player's last number, whether its view holds a battle and how
/// many start's events it was told.
fn opened(
    out: &[GameOutbound],
    (state, start): (&GameState, bool),
    rules: &GameRuleset,
    name: &str,
) -> (Vec<u32>, Vec<bool>, usize) {
    let players = state.players();
    let (mut next, mut battle) = (vec![0u32; players], vec![false; players]);
    let mut fired = 0;
    for (index, messages) in told(out, players).into_iter().enumerate() {
        let player = PlayerId::new(u8::try_from(index).unwrap());
        let observation = observe(state, rules, Viewer::Player(player));
        battle[index] = observation.battle.is_some();
        let mut expected = vec![ServerMessage::GameSnapshot { n: 1, observation }];
        // Without a timer, only that the game waits for another's level-up (E16 M5 T16).
        let clock = waiting(state, player);
        if clock != GameClock::default() {
            expected.push(ServerMessage::GameClock { n: 2, clock });
        }
        // E09 T92a (v143): the first group's day-1 turn start whole, as the player may see it.
        let at_start = if start { state.start_events() } else { &[] };
        let events = events(at_start, Viewer::Player(player));
        if !events.is_empty() {
            fired += events.len();
            let n = u32::try_from(expected.len()).unwrap() + 1;
            expected.push(ServerMessage::GameStartEvents { n, events });
        }
        if let Some((legal, castable)) = turn(state, rules, player) {
            let n = u32::try_from(expected.len()).unwrap() + 1;
            expected.push(ServerMessage::GameTurn { n, legal, castable });
        }
        assert_eq!(messages, expected, "{name}");
        next[index] = u32::try_from(messages.len()).unwrap();
    }
    (next, battle, fired)
}

/// What `player` sees of an untimed game's clock in `state` (E16 M5 T16): whether the game waits
/// for another player's level-up.
fn waiting(state: &GameState, player: PlayerId) -> GameClock {
    GameClock {
        waits: state.waiting_for().is_some_and(|owner| owner != player),
        ..GameClock::default()
    }
}

/// Each player's messages in `out`, decoded, in order.
fn told(out: &[GameOutbound], players: usize) -> Vec<Vec<ServerMessage>> {
    let mut told = vec![Vec::new(); players];
    for o in out {
        told[o.to.index()].push(codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap());
    }
    told
}

/// `player`'s own heroes' armies as `observe` gives them (E24 M8 T3d), by hero: on the map and in
/// its towns' garrisons.
fn own_armies(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Vec<(u16, Vec<ArmyStack>)> {
    let view = observe(state, rules, Viewer::Player(player));
    let on_map = (view.adventure.heroes.iter())
        .filter_map(|hero| hero.own.as_ref().map(|own| (hero.id, own.army.clone())));
    let held = (view.adventure.garrison_heroes.iter()).map(|hero| (hero.id, hero.own.army.clone()));
    let mut armies: Vec<(u16, Vec<ArmyStack>)> = on_map.chain(held).collect();
    armies.sort_by_key(|&(hero, _)| hero);
    armies
}

/// `player`'s own heroes' details as `observe` gives them (E24 M8 T3e1), by hero: those of the
/// heroes [`own_armies`] names.
fn own_details(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Vec<(u16, HeroDetails)> {
    let own = own_armies(state, rules, player);
    let view = observe(state, rules, Viewer::Player(player));
    let mut details: Vec<(u16, HeroDetails)> = (view.heroes.iter())
        .filter(|info| own.iter().any(|&(hero, _)| hero == info.id))
        .filter_map(|info| info.details.clone().map(|d| (info.id, d)))
        .collect();
    details.sort_by_key(|&(hero, _)| hero);
    details
}

/// A message's number.
fn number(message: &ServerMessage) -> u32 {
    match message {
        ServerMessage::GameSnapshot { n, .. }
        | ServerMessage::GameEvents { n, .. }
        | ServerMessage::GameStartEvents { n, .. }
        | ServerMessage::GameReveal { n, .. }
        | ServerMessage::GameDecision { n, .. }
        | ServerMessage::GameFacts { n, .. }
        | ServerMessage::GameArmies { n, .. }
        | ServerMessage::GameDetails { n, .. }
        | ServerMessage::GameQuests { n, .. }
        | ServerMessage::GameTurn { n, .. }
        | ServerMessage::GameAccepted { n, .. }
        | ServerMessage::GameRejected { n, .. }
        | ServerMessage::GameClock { n, .. }
        | ServerMessage::Snapshot { n, .. } => *n,
        other => panic!("not a game's message: {other:?}"),
    }
}

/// The turn `player` gets in `state`: none if it may not act.
fn turn(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Option<(Vec<GameCommand>, Vec<u16>)> {
    let legal: Vec<GameCommand> = legal_commands(state, rules, Actor::Player(player))
        .iter()
        .map(command)
        .collect();
    let castable = state
        .battle(player)
        .and_then(|battle| {
            let side = battle.side_of(player)?;
            (battle.state().side_to_act() == Some(side))
                .then(|| map::castable(battle.state(), rules.battle(), side))
        })
        .unwrap_or_default();
    (!legal.is_empty()).then_some((legal, castable))
}

/// What a run of the golden replays saw.
#[derive(Debug, Default)]
struct Seen {
    commands: usize,
    system: usize,
    snapshots: usize,
    turns: usize,
    casts: usize,
    restores: usize,
    reveals: usize,
    last_snapshots: usize,
    start_events: usize,
    clocks: usize,
    /// The `GameDecision`s (E24 M8 T3a).
    decisions: usize,
    /// The `GameFacts` (E24 M8 T3c) and the heroes they told.
    facts: (usize, usize),
    /// The open meetings' ally's heroes' facts they told (E24 M6 T4b3a).
    met: usize,
    /// The `GameArmies` (E24 M8 T3d) and the heroes they told.
    armies: (usize, usize),
    /// The `GameDetails` (E24 M8 T3e1) and the heroes they told.
    details: (usize, usize),
    /// The commands that ended the game, after which nobody has a turn (E10 T10b1a: the goal
    /// replays end at their first or second command).
    ends: usize,
    /// The most map commands a player spent in a turn and commands in a battle (E16 M5 T18), and
    /// the system's commands in a battle (T20).
    spent: (u32, u32, u32),
}

/// A player's own heroes' facts as it was last told them, with its open meeting's ally's hero's
/// (E24 M6 T4b3a).
type FactsKept = (Vec<(u16, HeroFacts)>, Option<(u16, HeroFacts)>);

/// Checks the player's messages `messages` after a command, their numbers from `next`: a
/// `GameAccepted` first if it sent `echo`, then its `GameEvents` (`told`), the last snapshot of
/// each battle of `ended` it owned a side of unless they open another battle for it, its
/// `GameReveal` when
/// its explored tiles grew since `grid`, the grid it was last told (then kept), its
/// `GameDecision` when its decision is not `decision`, the one it was last told (then kept; E24
/// M8 T3a), its `GameFacts` when its own heroes' facts are not `facts`, as it was last told them
/// (then kept; E24 M8 T3c), or its open meeting's ally's hero's are not (the second of `facts`;
/// E24 M6 T4b3a), its `GameArmies` when its own heroes' armies are not `armies`, as
/// `observe` gave them when it was last told (then kept; E24 M8 T3d), its `GameDetails` when its
/// own heroes' details are not `details`, as `observe` gave them when it was last told (then
/// kept; E24 M8 T3e1), its `GameQuests` when its quest log is not `quests`, the one it was last
/// told (then kept; E12 T17), a battle's snapshot when one opens for it, its clock when whether the game waits for another player's
/// level-up changed (`waits`, as last told; E16 M5 T16), its turn if it may act. `battle` is
/// whether its view holds a battle.
/// `events` with each world view `player` is shown built from the game after the command
/// (`h3_adventure::AdventureState::world_view` of the player, the spell and the mastery, packed
/// over the map): the session's view without pictures, as no host gives them here (E12 T34b's
/// `WorldViewed`, first cast by a golden at E12 T34c: `magi-world-s1`).
fn world_viewed(
    mut events: Vec<GameEvent>,
    (state, rules): (&GameState, &GameRuleset),
    player: PlayerId,
) -> Vec<GameEvent> {
    for event in &mut events {
        if let GameEvent::Adventure {
            event:
                AdventureEvent::WorldViewed {
                    spell,
                    mastery,
                    view,
                    ..
                },
        } = event
        {
            let adventure = state.adventure();
            let effect = map::game::world_effect(*spell);
            let parts = (rules.core(), rules.adventure());
            let built = adventure.world_view(parts, player, (effect, *mastery));
            *view = map::game::world_view(&built, adventure.map());
        }
    }
    events
}

#[allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a test's check of one viewer's messages"
)]
fn check(
    messages: &[ServerMessage],
    next: &mut u32,
    echo: Option<(u32, &GameCommand)>,
    (told, ended): (Vec<GameEvent>, &[OpenBattle]),
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (battle_held, grid, waits, last, facts, armies, details, quests): (
        &mut bool,
        &mut BitGrid,
        &mut GameClock,
        &mut Option<Decision>,
        &mut FactsKept,
        &mut Vec<(u16, Vec<ArmyStack>)>,
        &mut Vec<(u16, HeroDetails)>,
        &mut Vec<QuestLogEntry>,
    ),
    seen: &mut Seen,
) {
    for m in messages {
        *next += 1;
        assert_eq!(number(m), *next, "{m:?}");
    }
    let mut m = messages.iter();
    if let Some((seq, command)) = echo {
        assert_eq!(
            m.next(),
            Some(&ServerMessage::GameAccepted {
                n: number(&messages[0]),
                seq,
                command: command.clone(),
            })
        );
    }
    // The battle the command started last: a last view of another is not told beside its start.
    let started = told.iter().rev().find_map(|e| match e {
        GameEvent::BattleStarted { heroes, tile, .. } => Some((*heroes, *tile)),
        _ => None,
    });
    if told
        .iter()
        .any(|e| matches!(e, GameEvent::BattleEnded { .. }))
    {
        *battle_held = false;
    }
    let Some(ServerMessage::GameEvents { events, .. }) = m.next() else {
        panic!("no events: {messages:?}");
    };
    assert_eq!(*events, told);
    let observed = observe(state, rules, Viewer::Player(player)).battle;
    let mut rest: Vec<&ServerMessage> = m.collect();
    let named = |battle: &OpenBattle| {
        let heroes = battle.heroes().map(|hero| hero.map(|h| h.raw()));
        (heroes, map::game::pos(battle.tile()))
    };
    let told_last = |battle: &&OpenBattle| started.is_none_or(|b| named(battle) == b);
    for battle in ended.iter().filter(told_last) {
        if let Some(side) = battle.side_of(player) {
            let last = map::observe(battle.state(), rules.battle(), side);
            let Some(ServerMessage::Snapshot { observation, .. }) = rest.first() else {
                panic!("no last snapshot: {rest:?}");
            };
            assert_eq!(*observation, last);
            assert!(!*battle_held, "a last snapshot after its battle's end");
            seen.last_snapshots += 1;
            rest.remove(0);
        }
    }
    let now = state.adventure().explored(player).unwrap();
    if let Some(ServerMessage::GameReveal { reveal, .. }) = rest.first() {
        assert_ne!(now, grid, "a reveal only when the explored tiles grew");
        let viewer = Viewer::Player(player);
        assert_eq!(*reveal, map::game::reveal(state, rules, viewer, grid));
        assert!(!reveal.adventure.areas.is_empty());
        seen.reveals += 1;
        rest.remove(0);
    } else {
        assert_eq!(now, grid, "the explored tiles grew without a reveal");
    }
    grid.clone_from(now);
    let decision = map::game::decision(state, rules, Viewer::Player(player));
    if let Some(ServerMessage::GameDecision { decision: told, .. }) = rest.first() {
        assert_eq!(*told, decision);
        assert_ne!(*last, decision, "a decision only when it changed");
        seen.decisions += 1;
        rest.remove(0);
    } else {
        assert_eq!(*last, decision, "the decision changed untold");
    }
    *last = decision;
    let now = map::game::facts(state, rules, Viewer::Player(player));
    let mut changed = facts_changed(&facts.0, &now);
    // E24 M6 T4b3a: the open meeting's ally's hero's, after the own heroes', when they changed.
    let met = map::game::met_facts(state, rules, Viewer::Player(player));
    if met != facts.1 {
        changed.extend(met_told(met.as_ref()));
        seen.met += usize::from(met.is_some());
    }
    facts.1 = met;
    if let Some(ServerMessage::GameFacts { facts: told, .. }) = rest.first() {
        assert_eq!(*told, changed);
        assert!(!changed.is_empty(), "facts only when they changed");
        seen.facts.0 += 1;
        seen.facts.1 += told.len();
        rest.remove(0);
    } else {
        assert_eq!(changed, [], "the facts changed untold");
    }
    facts.0 = now;
    let now = own_armies(state, rules, player);
    let changed: Vec<ArmyTold> = (now.iter())
        .filter(|(hero, army)| !armies.contains(&(*hero, army.clone())))
        .map(|(hero, army)| ArmyTold {
            hero: *hero,
            army: army.clone(),
        })
        .collect();
    if let Some(ServerMessage::GameArmies { armies: told, .. }) = rest.first() {
        assert_eq!(*told, changed);
        assert!(!changed.is_empty(), "armies only when they changed");
        seen.armies.0 += 1;
        seen.armies.1 += told.len();
        rest.remove(0);
    } else {
        assert_eq!(changed, [], "the armies changed untold");
    }
    *armies = now;
    let now = own_details(state, rules, player);
    let changed: Vec<DetailsTold> = (now.iter())
        .filter(|&told| !details.contains(told))
        .map(|(hero, details)| DetailsTold {
            hero: *hero,
            details: details.clone(),
        })
        .collect();
    if let Some(ServerMessage::GameDetails { details: told, .. }) = rest.first() {
        assert_eq!(*told, changed);
        assert!(!changed.is_empty(), "details only when they changed");
        seen.details.0 += 1;
        seen.details.1 += told.len();
        rest.remove(0);
    } else {
        assert_eq!(changed, [], "the details changed untold");
    }
    *details = now;
    let now = map::game::quests(state, rules, Viewer::Player(player));
    if let Some(ServerMessage::GameQuests { quests: told, .. }) = rest.first() {
        assert_eq!(*told, now);
        assert_ne!(*quests, now, "a quest log only when it changed");
        rest.remove(0);
    } else {
        assert_eq!(*quests, now, "the quest log changed untold");
    }
    *quests = now;
    if let Some(ServerMessage::Snapshot { observation, .. }) = rest.first() {
        assert_eq!(Some(observation), observed.as_ref());
        assert!(
            started.is_some() || !*battle_held,
            "a snapshot only when a battle opens"
        );
        *battle_held = true;
        seen.snapshots += 1;
        rest.remove(0);
    } else {
        assert!(
            started.is_none() || observed.is_none(),
            "a battle opened without its snapshot"
        );
    }
    // The view holds a battle exactly when the viewer has one.
    assert_eq!(*battle_held, observed.is_some());
    let clock = waiting(state, player);
    if let Some(ServerMessage::GameClock { clock: told, .. }) = rest.first() {
        assert_eq!(*told, clock);
        assert_ne!(*waits, clock, "a clock only when it changed");
        seen.clocks += 1;
        rest.remove(0);
    } else {
        assert_eq!(*waits, clock, "the clock changed untold");
    }
    *waits = clock;
    match (rest.as_slice(), turn(state, rules, player)) {
        ([], None) => {}
        (
            [
                ServerMessage::GameTurn {
                    legal, castable, ..
                },
            ],
            Some((l, c)),
        ) => {
            assert_eq!((legal, castable), (&l, &c));
            seen.turns += 1;
            seen.casts += usize::from(!c.is_empty());
        }
        (rest, expected) => panic!("the turn: {rest:?} against {expected:?}"),
    }
}

#[test]
fn a_player_nobody_watches_is_told_nothing_and_changes_nothing() {
    // E24 L2: an in-process host's computer colours. The first player's frames and record are the
    // whole session's, the others' none, the game the same. Every eighth golden replay.
    let (mut nth, mut walked) = (0, 0);
    golden(|name, rules, setup, replay| {
        nth += 1;
        if nth % 8 != 1 {
            return;
        }
        let prepared = || {
            let options = options(replay.checkpoint_every);
            let manifest = manifest(rules, MAP);
            GameSession::prepare(rules, setup, replay.seed, manifest, options, replay.endless)
                .unwrap()
        };
        let first = PlayerId::new(0);
        let (mut all, mut out) = (Vec::new(), Vec::new());
        let mut whole = prepared().launch(&mut all);
        // One more than the game has: none.
        let others: Vec<PlayerId> = (1..=8).map(PlayerId::new).collect();
        let mut session = prepared().unwatched(&others).launch(&mut out);
        let mut own = Vec::new();
        for (seq, (actor, engine)) in (0..).zip(&replay.commands) {
            let wire = command(engine);
            for (session, out) in [(&mut whole, &mut all), (&mut session, &mut out)] {
                match actor {
                    Actor::Player(player) => session.play(*player, seq, wire.clone(), out),
                    Actor::System => session.system(wire.clone(), out),
                }
                .unwrap();
            }
            // The steps of the command are kept for the host that plays them (E24 L6), whoever sees
            // them; in no other session.
            assert!(whole.walked().is_empty(), "{name}");
            if *actor == Actor::Player(first) {
                let steps = session.walked().iter();
                own.extend(steps.map(|&(hero, _, left)| (hero.raw(), left)));
            }
            walked += session.walked().len();
        }
        // A refusal is told to nobody there either.
        let refused = GameCommand::Battle {
            command: crate::wire::Command::Retreat {},
        };
        assert!(
            session
                .play(PlayerId::new(1), 0, refused, &mut out)
                .is_err()
        );
        all.retain(|frame| frame.to == first);
        assert!(out == all, "{name}: the first player's frames");
        assert_eq!(session.record(first), whole.record(first), "{name}");
        assert_eq!(session.state(), whole.state(), "{name}");
        assert!(
            session.walked().is_empty(),
            "a refused command walks nobody"
        );
    });
    assert!(walked > 0);
}

#[test]
fn the_golden_replays_run_through_the_session() {
    let mut seen = Seen::default();
    golden(|name, rules, setup, replay| {
        let mut out = Vec::new();
        let options = options(replay.checkpoint_every);
        // E10 T4, decision 26: the fixtures' switch, as the replay recorded it.
        let start = if replay.endless {
            GameSession::start_endless
        } else {
            GameSession::start
        };
        let restore = if replay.endless {
            GameSession::restore_endless
        } else {
            GameSession::restore
        };
        let mut session = start(
            rules,
            setup,
            replay.seed,
            manifest(rules, MAP),
            options,
            &mut out,
        )
        .unwrap();
        assert_eq!(*session.manifest(), manifest(rules, MAP));
        let mut shadow = replay.new_game(rules, setup).unwrap();
        let players = shadow.players();
        let ids: Vec<PlayerId> = (0..=u8::MAX).take(players).map(PlayerId::new).collect();
        let mut sent = vec![Vec::new(); players];
        frames(&out, &mut sent);
        // The start: each player's snapshot, its start's events, then its turn.
        let (mut next, mut battle, fired) = opened(&out, (&shadow, true), rules, name);
        seen.start_events += fired;
        let mut clocks: Vec<GameClock> = ids.iter().map(|&p| waiting(&shadow, p)).collect();
        let mut grids: Vec<BitGrid> = ids
            .iter()
            .map(|&p| shadow.adventure().explored(p).unwrap().clone())
            .collect();
        // Each player's decision as its snapshot told it (E24 M8 T3a).
        let mut decisions: Vec<Option<Decision>> = ids
            .iter()
            .map(|&p| map::game::decision(&shadow, rules, Viewer::Player(p)))
            .collect();
        // Each player's own heroes' facts as its snapshot told them (E24 M8 T3c), with its open
        // meeting's ally's hero's (E24 M6 T4b3a).
        let mut facts: Vec<FactsKept> = ids
            .iter()
            .map(|&p| {
                let viewer = Viewer::Player(p);
                let own = map::game::facts(&shadow, rules, viewer);
                (own, map::game::met_facts(&shadow, rules, viewer))
            })
            .collect();
        // Each player's own heroes' armies as its snapshot told them (E24 M8 T3d).
        let mut armies: Vec<Vec<(u16, Vec<ArmyStack>)>> = (ids.iter())
            .map(|&p| own_armies(&shadow, rules, p))
            .collect();
        // And their details (E24 M8 T3e1).
        let mut details: Vec<Vec<(u16, HeroDetails)>> = (ids.iter())
            .map(|&p| own_details(&shadow, rules, p))
            .collect();
        // Each player's quest log as its snapshot told it (E12 T17).
        let mut quests: Vec<Vec<QuestLogEntry>> = (ids.iter())
            .map(|&p| map::game::quests(&shadow, rules, Viewer::Player(p)))
            .collect();
        assert!(session.system_legal().is_empty());
        assert_eq!(
            session.drain_entries().count(),
            0,
            "a start journals nothing"
        );
        let mut entries = Vec::new();
        let middle = replay.commands.len().div_ceil(2);
        for (seq, (actor, engine)) in replay.commands.iter().enumerate() {
            let seq = u32::try_from(seq).unwrap();
            let wire = command(engine);
            let mut kept = Kept::default();
            apply(&mut shadow, rules, *actor, engine.clone(), &mut kept).unwrap();
            out.clear();
            match *actor {
                Actor::Player(player) => session.play(player, seq, wire.clone(), &mut out),
                Actor::System => {
                    // The host's own commands for a player are never listed (ADR-0017 point 2;
                    // E10 T6a: `towns-handover-s1`'s hand-overs and turn's end).
                    let own = matches!(engine, h3_game::GameCommand::System(_));
                    assert!(
                        own || !session.system_legal().is_empty(),
                        "{name} command {seq}"
                    );
                    seen.system += 1;
                    session.system(wire.clone(), &mut out)
                }
            }
            .unwrap();
            assert_eq!(session.state().state_hash(), shadow.state_hash());
            let (in_turn, in_battle, system) = session.spent();
            seen.spent = (
                seen.spent.0.max(in_turn),
                seen.spent.1.max(in_battle),
                seen.spent.2.max(system),
            );
            frames(&out, &mut sent);
            // The journal's entries: the command, then the checkpoint when one is due.
            let drained: Vec<GameEntry> = session.drain_entries().collect();
            let mut expected = vec![GameEntry::Command(*actor, engine.clone())];
            let done = usize::try_from(seq).unwrap() + 1;
            if done % usize::try_from(replay.checkpoint_every).unwrap() == 0 {
                expected.push(GameEntry::Checkpoint(shadow.state_hash()));
            }
            assert_eq!(drained, expected, "{name} command {seq}");
            entries.extend(drained);
            for (&player, messages) in ids.iter().zip(told(&out, players)) {
                let echo = (*actor == Actor::Player(player)).then_some((seq, &wire));
                check(
                    &messages,
                    &mut next[player.index()],
                    echo,
                    // E10 T10c (v100): the viewer's score with the game's end; E12 T34c: each
                    // world view it is shown.
                    (
                        world_viewed(
                            ended(
                                events(&kept.events, Viewer::Player(player)),
                                (shadow.score(player), shadow.end_town(rules, player)),
                            ),
                            (&shadow, rules),
                            player,
                        ),
                        &kept.ended,
                    ),
                    &shadow,
                    rules,
                    player,
                    (
                        &mut battle[player.index()],
                        &mut grids[player.index()],
                        &mut clocks[player.index()],
                        &mut decisions[player.index()],
                        &mut facts[player.index()],
                        &mut armies[player.index()],
                        &mut details[player.index()],
                        &mut quests[player.index()],
                    ),
                    &mut seen,
                );
            }
            seen.commands += 1;
            seen.ends += usize::from(shadow.is_over());
            // Halfway, the entries so far restore the game as it stands, told afresh.
            if done == middle {
                let mut told_again = Vec::new();
                let restored = restore(
                    rules,
                    setup,
                    replay.seed,
                    manifest(rules, MAP),
                    options,
                    &entries,
                    &mut told_again,
                )
                .unwrap();
                assert_eq!(restored.state().state_hash(), shadow.state_hash(), "{name}");
                assert_eq!(*restored.journal(), *session.journal(), "{name}");
                opened(&told_again, (&shadow, false), rules, name);
                let mut again = vec![Vec::new(); players];
                frames(&told_again, &mut again);
                for (&player, lines) in ids.iter().zip(&again) {
                    let expected = record(&restored, player, 1, lines);
                    assert_eq!(restored.record(player), Some(expected));
                }
                seen.restores += 1;
            }
        }
        assert_eq!(session.state().state_hash(), replay.final_hash, "{name}");
        // The journal is the replay's.
        let journal = GameJournal {
            seed: replay.seed,
            commands: Some(replay.commands.clone()),
            accepted: replay.commands.len(),
            checkpoint_every: replay.checkpoint_every,
            checkpoints: replay.checkpoints.clone(),
        };
        assert_eq!(*session.journal(), journal, "{name}");
        // Each player's record: its header, then every frame it was sent.
        for (&player, lines) in ids.iter().zip(&sent) {
            assert_eq!(
                session.record(player),
                Some(record(&session, player, 1, lines))
            );
        }
        let outside = PlayerId::new(u8::try_from(players).unwrap());
        assert_eq!(session.record(outside), None);
    });
    // Every kind of message was seen.
    assert!(seen.commands > 14_000, "{seen:?}");
    assert!(seen.system > 0, "{seen:?}");
    assert!(seen.snapshots > 0, "{seen:?}");
    assert!(
        seen.turns + seen.ends >= seen.commands - seen.system,
        "{seen:?}"
    );
    assert!(seen.ends > 6, "{seen:?}");
    assert!(seen.casts > 0, "{seen:?}");
    assert!(seen.reveals > 1_000, "{seen:?}");
    assert!(seen.last_snapshots > 0, "{seen:?}");
    assert!(seen.start_events > 0, "{seen:?}");
    assert!(seen.clocks > 0, "{seen:?}");
    assert!(seen.decisions > 0, "{seen:?}");
    // 270 and 275 when measured (E24 M8 T3c).
    assert!(
        seen.facts.0 > 200 && seen.facts.1 > seen.facts.0,
        "{seen:?}"
    );
    // E24 M6 T4b3a: `teams-conquest-s1`'s meeting with an ally's hero, its opening and the gift.
    assert!(seen.met >= 2, "{seen:?}");
    // E24 M8 T3d: a battle's survivors, a join's creatures, every change of an own army (141 and
    // 145 when measured).
    assert!(
        seen.armies.0 > 100 && seen.armies.1 >= seen.armies.0,
        "{seen:?}"
    );
    // E24 M8 T3e1: a new day's spell points, an added artifact's place, a level-up's offered
    // levels, every change of an own hero's details.
    assert!(
        seen.details.0 > 100 && seen.details.1 >= seen.details.0,
        "{seen:?}"
    );
    assert_eq!(seen.restores, 186, "{seen:?}");
    // The server's bounds counted, never met (E16 M5 T18: 26 and 348 when measured; T20: the
    // system's 505 in one battle).
    assert!(seen.spent.0 > 10 && seen.spent.1 > 100, "{seen:?}");
    assert!(seen.spent.2 > 100, "{seen:?}");
}

/// A meeting with an ally's hero over the session (E24 M6 T4b3a, GAM-TEM-003, v133;
/// `teams-conquest-s1`'s first three commands): the visitor's owner is told the hero's facts as
/// its owner has them (`map::game::met_facts`) after the opening and after a gift, after its own
/// heroes', and nothing of them at the close, which its fold ends; a snapshot inside the meeting
/// holds them apart from its own heroes' facts, so that the next command tells no end of them. Its
/// fold of every frame is `observe`'s after each command.
#[test]
fn a_meeting_s_ally_hero_s_facts_are_told_to_the_visitor_s_owner_until_its_close() {
    let (rules, setup, replay) = one("teams-conquest-s1");
    let (red, players) = (PlayerId::new(0), 3);
    let options = options(replay.checkpoint_every);
    let mut out = Vec::new();
    let mut session = GameSession::start(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options,
        &mut out,
    )
    .unwrap();
    // Red's messages folded into its view, which is `observe`'s; its `GameFacts`' entries.
    let red_told = |view: &mut Option<GameObservation>, out: &[GameOutbound], state: &GameState| {
        let messages = told(out, players).swap_remove(red.index());
        for message in &messages {
            super::game_mutation::client(view, message);
        }
        assert_eq!(
            view.as_ref(),
            Some(&observe(state, &rules, Viewer::Player(red)))
        );
        (messages.iter())
            .filter_map(|m| match m {
                ServerMessage::GameFacts { facts, .. } => Some(facts.clone()),
                _ => None,
            })
            .flatten()
            .collect::<Vec<FactsTold>>()
    };
    let mut view = None;
    red_told(&mut view, &out, session.state());
    let play = |session: &mut GameSession<'_>, at: usize, out: &mut Vec<GameOutbound>| {
        let (actor, engine) = &replay.commands[at];
        assert_eq!(*actor, Actor::Player(red));
        out.clear();
        let seq = u32::try_from(at).unwrap();
        session.play(red, seq, command(engine), out).unwrap();
    };
    // The meeting opens: its ally's hero's facts told after the opening, the last entry.
    play(&mut session, 0, &mut out);
    let met = map::game::met_facts(session.state(), &rules, Viewer::Player(red)).unwrap();
    assert_eq!(
        session
            .state()
            .meeting_ally_of(red)
            .map(h3_contracts::HeroId::raw),
        Some(met.0)
    );
    let facts = red_told(&mut view, &out, session.state());
    assert_eq!(facts.last(), met_told(Some(&met)).last());
    let entries: Vec<GameEntry> = session.drain_entries().collect();
    // The gift: the hero's facts told again, with its new stack.
    play(&mut session, 1, &mut out);
    let gift = map::game::met_facts(session.state(), &rules, Viewer::Player(red)).unwrap();
    assert_ne!(gift, met);
    let facts = red_told(&mut view, &out, session.state());
    let of_met: Vec<&FactsTold> = facts.iter().filter(|t| t.hero == met.0).collect();
    assert_eq!(of_met, met_told(Some(&gift)).iter().collect::<Vec<_>>());
    // The close: nothing told of them; the fold ends them.
    play(&mut session, 2, &mut out);
    let facts = red_told(&mut view, &out, session.state());
    assert!(facts.iter().all(|t| t.hero != met.0), "{facts:?}");
    let info = |view: &Option<GameObservation>| {
        let view = view.as_ref().unwrap();
        view.heroes.iter().find(|h| h.id == met.0).unwrap().clone()
    };
    assert_eq!(info(&view).facts, None);
    // A restore inside the meeting: red's snapshot holds them; the gift tells them again and no
    // end of them.
    out.clear();
    let mut restored = GameSession::restore(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options,
        &entries,
        &mut out,
    )
    .unwrap();
    let mut view = None;
    red_told(&mut view, &out, restored.state());
    assert_eq!(info(&view).facts, Some(met.1.clone()));
    play(&mut restored, 1, &mut out);
    let facts = red_told(&mut view, &out, restored.state());
    let of_met: Vec<&FactsTold> = facts.iter().filter(|t| t.hero == met.0).collect();
    assert_eq!(of_met, met_told(Some(&gift)).iter().collect::<Vec<_>>());
}

/// A quest log over the session (E12 T17, ADV-QST-011, v136): the duel's map with a Seer's Hut on
/// red's first hero's tile, its quest blue's (`Mission::Player`, which red's hero never meets).
/// Red's hero revisits it: red is told its log with the hut in a `GameQuests` after its other
/// messages of the command and before its turn; blue is told nothing of it (its log is
/// unchanged). Revisited again, nobody's log changes and nobody is told one. Each player's fold of
/// every frame is `observe`'s after each command.
#[test]
fn a_players_quest_log_is_told_when_it_changes() {
    use h3_adventure::{
        AdventureCommand, Holds, Mission, ObjectSetup, QuestSetup, RewardRecord, Scenery, TileMask,
    };
    use h3_contracts::HeroId;
    let (rules, mut setup, replay) = one("duel-s3560-d28");
    let start = replay.new_game(&rules, &setup).unwrap();
    let hero = |id| start.adventure().hero(HeroId::new(id)).unwrap();
    let (red, blue, at) = (hero(0).owner, hero(1).owner, hero(0).pos);
    let seer = rules
        .adventure()
        .object_type_by_key("base:seer_hut")
        .unwrap();
    let reward = RewardRecord {
        hero: h3_heroes::HeroReward {
            experience: 500,
            ..Default::default()
        },
        ..Default::default()
    };
    setup.map.objects.push(ObjectSetup {
        anchor: at,
        blocked: TileMask::default(),
        visitable: TileMask::from_bits(1),
        object_type: Some(seer),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        scenery: Scenery::Other,
        class: 0,
        holds: Holds::Quest(std::boxed::Box::new(QuestSetup {
            mission: Mission::Player(blue),
            deadline: Some(9),
            reward: Some(reward),
        })),
        owner: None,
    });
    let mut out = Vec::new();
    let session = GameSession::prepare(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options(0),
        replay.endless,
    )
    .unwrap();
    let mut session = session.launch(&mut out);
    assert_eq!(session.state().turn_group()[0], red);
    let players = session.state().players();
    // Each player's messages folded into its view, which is `observe`'s; its `GameQuests`' logs.
    let mut views: Vec<Option<GameObservation>> = vec![None; players];
    let mut fold = |out: &[GameOutbound], state: &GameState| {
        let mut logs = Vec::new();
        for ((view, messages), player) in views.iter_mut().zip(told(out, players)).zip(0..) {
            for message in &messages {
                super::game_mutation::client(view, message);
            }
            let viewer = Viewer::Player(PlayerId::new(player));
            assert_eq!(view.as_ref(), Some(&observe(state, &rules, viewer)));
            let at = messages
                .iter()
                .position(|m| matches!(m, ServerMessage::GameQuests { .. }));
            // After every other message of the command but a battle's snapshot, the clock and the
            // turn.
            if let Some(at) = at {
                assert!(messages[at + 1..].iter().all(|m| matches!(
                    m,
                    ServerMessage::Snapshot { .. }
                        | ServerMessage::GameSnapshot { .. }
                        | ServerMessage::GameClock { .. }
                        | ServerMessage::GameTurn { .. }
                )));
            }
            logs.push(at.map(|at| match &messages[at] {
                ServerMessage::GameQuests { quests, .. } => quests.clone(),
                other => panic!("{other:?}"),
            }));
        }
        logs
    };
    assert_eq!(fold(&out, session.state()), vec![None; players]);
    let revisit = command(&h3_game::GameCommand::Adventure(
        AdventureCommand::Revisit {
            hero: HeroId::new(0),
        },
    ));
    out.clear();
    session.play(red, 0, revisit.clone(), &mut out).unwrap();
    let words = {
        let state = session.state();
        let log = (state.adventure()).quest_log(rules.adventure(), state.heroes(), red);
        assert_eq!(log.len(), 1);
        log[0].clone()
    };
    assert!(words.variant < 3 && words.seer.is_some_and(|seer| seer < 48));
    let logged = QuestLogEntry {
        object_type: seer.raw(),
        anchor: Pos {
            x: at.x,
            y: at.y,
            level: at.level,
        },
        mission: QuestMission::Player { player: blue.raw() },
        deadline: Some(9),
        reward: Some(Reward {
            experience: 500,
            primary: [0; 4],
            skills: vec![],
            mana: 0,
            morale: 0,
            luck: 0,
            artifacts: vec![],
            spells: vec![],
            resources: vec![],
            creatures: vec![],
        }),
        // v171 (E24 L9, ADV-QST-014): the game's own draw, as its state's log tells it.
        variant: words.variant,
        seer: words.seer,
        hero: None,
    };
    let mut expected = vec![None; players];
    expected[red.index()] = Some(vec![logged]);
    assert_eq!(fold(&out, session.state()), expected);
    out.clear();
    session.play(red, 1, revisit, &mut out).unwrap();
    assert_eq!(fold(&out, session.state()), vec![None; players]);
}

/// A game on a fixture map: its rules and setup.
pub(super) fn duel() -> (&'static GameRuleset, GameSetup) {
    let rules = &*RULES;
    let map = include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m");
    let m = h3_map::read(map, &h3_map::Limits::default()).unwrap();
    (rules, h3_map::import(&m, rules).unwrap())
}

#[test]
fn a_rejected_command_changes_nothing_and_is_told_to_its_player_alone() {
    let (rules, setup) = duel();
    let mut out = Vec::new();
    let mut session =
        GameSession::start(rules, &setup, 3, manifest(rules, MAP), options(0), &mut out).unwrap();
    let players = session.state().players();
    let started = told(&out, players);
    let acting = session.state().turn_group()[0];
    let waiting = PlayerId::new(u8::from(acting.raw() == 0));
    assert!(!session.state().is_acting(waiting));
    let hash = session.state().state_hash();
    let last = |p: PlayerId| u32::try_from(started[p.index()].len()).unwrap();
    // Out of its turn: told to it alone, numbered on.
    out.clear();
    let code = session.play(waiting, 4, GameCommand::EndTurn {}, &mut out);
    assert_eq!(
        code,
        Err(GameReject::NotYourTurn {
            player: waiting.raw()
        })
    );
    assert_eq!(session.state().state_hash(), hash);
    let rejected = |n, seq, code| {
        vec![GameOutbound {
            to: waiting,
            frame: codec::encode_text(&ServerMessage::GameRejected { n, seq, code }),
            command: 0,
        }]
    };
    assert_eq!(out, rejected(last(waiting) + 1, 4, code.unwrap_err()));
    // A building beyond any record, refused before the engine.
    out.clear();
    let build = GameCommand::Town {
        command: TownCommand::Build {
            town: 0,
            building: 64,
        },
    };
    let code = session.play(waiting, 5, build, &mut out).unwrap_err();
    assert_eq!(
        code,
        GameReject::Town {
            error: TownReject::UnknownBuilding {}
        }
    );
    assert_eq!(out, rejected(last(waiting) + 2, 5, code));
    // E16 M5 T14 (v56): a seat's system command, the system actor's alone.
    out.clear();
    let end_acting = GameCommand::System {
        command: SystemCommand::EndTurn {
            player: acting.raw(),
        },
    };
    let code = session.play(waiting, 6, end_acting, &mut out).unwrap_err();
    assert_eq!(code, GameReject::SystemOnly {});
    assert_eq!(out, rejected(last(waiting) + 3, 6, code));
    // A player outside the game is told nothing; nor is the system actor.
    out.clear();
    let outside = PlayerId::new(200);
    assert_eq!(
        session.play(outside, 6, GameCommand::EndTurn {}, &mut out),
        Err(GameReject::UnknownPlayer { player: 200 })
    );
    assert_eq!(
        session.system(GameCommand::EndTurn {}, &mut out),
        Err(GameReject::NotForSystem {})
    );
    let end_waiting = GameCommand::System {
        command: SystemCommand::EndTurn {
            player: waiting.raw(),
        },
    };
    assert_eq!(
        session.system(end_waiting, &mut out),
        Err(GameReject::NotYourTurn {
            player: waiting.raw()
        })
    );
    assert!(out.is_empty());
    assert!(session.system_legal().is_empty());
    assert_eq!(session.state().state_hash(), hash);
    // The acting player's command is accepted: its echo first, then every player's events.
    session
        .play(acting, 7, GameCommand::EndTurn {}, &mut out)
        .unwrap();
    assert_ne!(session.state().state_hash(), hash);
    let after = told(&out, players);
    assert_eq!(
        after[acting.index()][0],
        ServerMessage::GameAccepted {
            n: last(acting) + 1,
            seq: 7,
            command: GameCommand::EndTurn {},
        }
    );
    assert!(matches!(
        after[waiting.index()][0],
        ServerMessage::GameEvents { n, .. } if n == last(waiting) + 4
    ));
}

/// E16 M5 T14 (v56): the system's end of a player's turn is told as the player's own, but for
/// its echo, and journaled as the system actor's.
#[test]
fn the_systems_end_of_a_turn_is_told_as_the_players_own() {
    let (rules, setup) = duel();
    let start = |out: &mut Vec<GameOutbound>| {
        GameSession::start(rules, &setup, 3, manifest(rules, MAP), options(0), out).unwrap()
    };
    let (mut own, mut by_system) = (start(&mut Vec::new()), start(&mut Vec::new()));
    let players = own.state().players();
    let acting = own.state().turn_group()[0];
    let (mut ended, mut timed_out) = (Vec::new(), Vec::new());
    own.play(acting, 1, GameCommand::EndTurn {}, &mut ended)
        .unwrap();
    let end = SystemCommand::EndTurn {
        player: acting.raw(),
    };
    let command = GameCommand::System { command: end };
    by_system.system(command.clone(), &mut timed_out).unwrap();
    assert_eq!(by_system.state().state_hash(), own.state().state_hash());
    let (mut ended, timed_out) = (told(&ended, players), told(&timed_out, players));
    assert!(matches!(
        ended[acting.index()].remove(0),
        ServerMessage::GameAccepted { .. }
    ));
    let renumbered = |messages: &[ServerMessage]| -> Vec<ServerMessage> {
        messages
            .iter()
            .map(|m| {
                let mut m = m.clone();
                if let ServerMessage::GameEvents { n, .. } | ServerMessage::GameTurn { n, .. } =
                    &mut m
                {
                    *n = 0;
                }
                m
            })
            .collect()
    };
    for player in 0..players {
        assert_eq!(renumbered(&ended[player]), renumbered(&timed_out[player]));
    }
    let entries: Vec<GameEntry> = by_system.drain_entries().collect();
    let engine = map::game::command_to_engine(command).unwrap();
    assert!(entries.contains(&GameEntry::Command(Actor::System, engine)));
}

#[test]
fn a_setup_that_starts_no_game_sends_nothing() {
    let (rules, setup) = duel();
    let setup = GameSetup {
        difficulty: 200,
        ..setup
    };
    let mut out = Vec::new();
    let started = GameSession::start(rules, &setup, 3, manifest(rules, MAP), options(0), &mut out);
    assert_eq!(
        started.map(|_| ()),
        Err(h3_game::GameSetupError::Difficulty(200))
    );
    let restored = GameSession::restore(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        options(0),
        &[],
        &mut out,
    );
    assert_eq!(
        restored.map(|_| ()),
        Err(GameRestoreError::Setup(
            h3_game::GameSetupError::Difficulty(200)
        ))
    );
    assert_eq!(out, Vec::<GameOutbound>::new());
}

/// A duel of `commands` accepted commands, a checkpoint after each: its session and journal.
fn journaled(
    rules: &'static GameRuleset,
    setup: &GameSetup,
    commands: usize,
) -> (GameSession<'static>, Vec<GameEntry>) {
    let mut out = Vec::new();
    let mut session =
        GameSession::start(rules, setup, 3, manifest(rules, MAP), options(1), &mut out).unwrap();
    let mut entries = Vec::new();
    for seq in 0..commands {
        let (player, legal) = (0..session.state().players())
            .map(|p| PlayerId::new(u8::try_from(p).unwrap()))
            .find_map(|p| {
                let legal = legal_commands(session.state(), rules, Actor::Player(p));
                (!legal.is_empty()).then_some((p, legal))
            })
            .unwrap();
        let end = legal
            .iter()
            .find(|c| matches!(c, h3_game::GameCommand::EndTurn))
            .unwrap_or(&legal[0]);
        let seq = u32::try_from(seq).unwrap();
        session.play(player, seq, command(end), &mut out).unwrap();
        entries.extend(session.drain_entries());
    }
    (session, entries)
}

/// The restore of `entries` on the duel: its session, or why not.
fn restored(
    rules: &'static GameRuleset,
    setup: &GameSetup,
    entries: &[GameEntry],
) -> Result<GameSession<'static>, GameRestoreError> {
    GameSession::restore(
        rules,
        setup,
        3,
        manifest(rules, MAP),
        options(1),
        entries,
        &mut Vec::new(),
    )
}

#[test]
fn a_journal_that_is_not_its_rerun_restores_nothing() {
    let (rules, setup) = duel();
    let (session, entries) = journaled(rules, &setup, 6);
    assert_eq!(entries.len(), 12, "a checkpoint after each command");
    let back = restored(rules, &setup, &entries).unwrap();
    assert_eq!(back.state().state_hash(), session.state().state_hash());
    let restore = |entries: &[GameEntry]| restored(rules, &setup, entries).err();
    // A flipped hash.
    let mut flipped = entries.clone();
    flipped[3] = GameEntry::Checkpoint(1);
    assert_eq!(
        restore(&flipped),
        Some(GameRestoreError::Diverged { at: 3 })
    );
    // A checkpoint out of place, or one where none is due.
    let mut early = entries.clone();
    early.swap(1, 2);
    assert_eq!(restore(&early), Some(GameRestoreError::Diverged { at: 1 }));
    let mut extra = entries.clone();
    extra.push(GameEntry::Checkpoint(0));
    assert_eq!(
        restore(&extra),
        Some(GameRestoreError::Diverged { at: entries.len() })
    );
    // A command the engine refuses: its player's, out of its turn.
    let GameEntry::Command(Actor::Player(acting), _) = entries[2] else {
        panic!("{entries:?}");
    };
    let waiting = PlayerId::new(u8::from(acting.raw() == 0));
    let mut wrong = entries.clone();
    wrong[2] = GameEntry::Command(Actor::Player(waiting), h3_game::GameCommand::EndTurn);
    assert_eq!(
        restore(&wrong),
        Some(GameRestoreError::Rejected {
            at: 2,
            error: h3_game::GameCommandError::NotYourTurn(waiting),
        })
    );
}

#[test]
fn a_restore_tells_the_last_commands_as_they_were_played() {
    // E24 L8: from an entry on, every player is told what each command told it, after the game as
    // it stood before that entry: its frames folded are its view, however far back they begin.
    let (rules, setup) = duel();
    let (session, entries) = journaled(rules, &setup, 6);
    let built = || {
        let prepared =
            GameSession::prepare(rules, &setup, 3, manifest(rules, MAP), options(1), false);
        prepared.unwrap()
    };
    let mut lengths = Vec::new();
    for since in [0, 5, entries.len(), usize::MAX] {
        let mut out = Vec::new();
        let back = built().restored_since(&entries, since, &mut out).unwrap();
        assert_eq!(back.state().state_hash(), session.state().state_hash());
        assert_eq!(*back.journal(), *session.journal());
        for player in [0, 1].map(PlayerId::new) {
            let mut view = None;
            let mut told = 0;
            for frame in out.iter().filter(|frame| frame.to == player) {
                match codec::decode_server(frame.frame.as_bytes(), usize::MAX).unwrap() {
                    ServerMessage::GameSnapshot { observation, .. } => view = Some(observation),
                    ServerMessage::GameEvents { events, .. } => {
                        told += 1;
                        for event in &events {
                            view.as_mut().unwrap().fold(event);
                        }
                    }
                    ServerMessage::GameReveal { reveal, .. } => {
                        view.as_mut().unwrap().reveal(&reveal);
                    }
                    ServerMessage::GameDecision { decision, .. } => {
                        view.as_mut().unwrap().decision_told(decision.as_ref());
                    }
                    ServerMessage::GameFacts { facts, .. } => {
                        view.as_mut().unwrap().facts_told(&facts);
                    }
                    ServerMessage::GameArmies { armies, .. } => {
                        view.as_mut().unwrap().armies_told(&armies);
                    }
                    ServerMessage::GameDetails { details, .. } => {
                        view.as_mut().unwrap().details_told(&details);
                    }
                    ServerMessage::GameQuests { quests, .. } => {
                        view.as_mut().unwrap().quests_told(&quests);
                    }
                    _ => {}
                }
            }
            let now = observe(back.state(), rules, Viewer::Player(player));
            assert_eq!(view, Some(now), "since {since}, player {}", player.index());
            lengths.push(told);
        }
    }
    // Every command; those from the fifth entry on (a checkpoint after each command); none.
    assert_eq!(lengths, [6, 6, 3, 3, 0, 0, 0, 0]);
    // By itself from the last round on: the last turn's end of the player whose turn runs.
    let mut out = Vec::new();
    let back = built().restored_told(&entries, &mut out).unwrap();
    assert_eq!(back.state().state_hash(), session.state().state_hash());
    let ended = |player: PlayerId| {
        let mine = out.iter().filter(|frame| frame.to == player);
        mine.map(|frame| frame.frame.matches("TurnEnded").count())
            .sum::<usize>()
    };
    assert_eq!([0, 1].map(|p| ended(PlayerId::new(p))), [2, 2]);
    // What the engine refuses is refused at its place, told or not.
    let mut wrong = entries.clone();
    wrong[6] = wrong[8].clone();
    let refused = built().restored_since(&wrong, 2, &mut Vec::new()).err();
    assert!(
        matches!(refused, Some(GameRestoreError::Rejected { at: 6, .. })),
        "{refused:?}"
    );
}

#[test]
fn a_journal_cut_short_is_completed() {
    let (rules, setup) = duel();
    let (session, entries) = journaled(rules, &setup, 4);
    // A crash between the last command and its checkpoint: the restore makes the checkpoint.
    let cut = &entries[..entries.len() - 1];
    let mut back = restored(rules, &setup, cut).unwrap();
    assert_eq!(
        back.drain_entries().collect::<Vec<_>>(),
        [entries[entries.len() - 1].clone()]
    );
    assert_eq!(*back.journal(), *session.journal());
    // The restored game goes on, journaling on.
    let mut out = Vec::new();
    let acting = back.state().turn_group()[0];
    back.play(acting, 0, GameCommand::EndTurn {}, &mut out)
        .unwrap();
    let after: Vec<GameEntry> = back.drain_entries().collect();
    assert!(matches!(
        after.as_slice(),
        [GameEntry::Command(..), GameEntry::Checkpoint(_)]
    ));
    assert_eq!(back.journal().accepted, 5);
}

/// Whether a frame is a whole game's snapshot.
fn snapshot(frame: &str) -> bool {
    frame.starts_with(r#"{"GameSnapshot":"#)
}

#[test]
fn a_record_is_cut_at_its_snapshots_within_its_bound() {
    const BOUND: usize = 48 << 10;
    let (rules, setup, replay) = one("towns-s173-d21");
    let bounded = GameOptions {
        record_bytes: BOUND,
        ..options(0)
    };
    let mut out = Vec::new();
    let mut session = GameSession::start(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        bounded,
        &mut out,
    )
    .unwrap();
    let players = session.state().players();
    let ids: Vec<PlayerId> = (0..=u8::MAX).take(players).map(PlayerId::new).collect();
    let mut sent = vec![Vec::new(); players];
    frames(&out, &mut sent);
    // The bytes each player was sent since its last snapshot: the start's after its own.
    let mut since: Vec<usize> = (sent.iter())
        .map(|lines| {
            let after = lines.iter().rev().take_while(|l| !snapshot(l));
            after.map(|l| l.len() + 1).sum()
        })
        .collect();
    let (mut fresh, mut in_battle) = (0, 0);
    for (seq, (actor, engine)) in replay.commands.iter().enumerate() {
        let seq = u32::try_from(seq).unwrap();
        out.clear();
        match *actor {
            Actor::Player(player) => session.play(player, seq, command(engine), &mut out),
            Actor::System => session.system(command(engine), &mut out),
        }
        .unwrap();
        let mut now = vec![Vec::new(); players];
        frames(&out, &mut now);
        for (&player, frames) in ids.iter().zip(&now) {
            let i = player.index();
            // The turns come after the session's look at its bound.
            let turns = frames.iter().filter(|f| f.starts_with(r#"{"GameTurn":"#));
            let turns: usize = turns.map(|f| f.len() + 1).sum();
            for (k, frame) in frames.iter().enumerate() {
                if !snapshot(frame) {
                    since[i] += frame.len() + 1;
                    continue;
                }
                // A fresh snapshot only past half the bound, as observed (inside a battle too,
                // E16 M5 T12: it holds the battle's view), after the command's other messages
                // but the turn.
                assert!(since[i] > BOUND / 2, "{seq}");
                let observation = observe(session.state(), &rules, Viewer::Player(player));
                in_battle += usize::from(observation.battle.is_some());
                let message = ServerMessage::GameSnapshot {
                    n: number(&codec::decode_server(frame.as_bytes(), usize::MAX).unwrap()),
                    observation,
                };
                assert_eq!(*frame, codec::encode_text(&message), "{seq}");
                assert!(
                    frames[k + 1..]
                        .iter()
                        .all(|f| f.starts_with(r#"{"GameTurn":"#))
                );
                since[i] = 0;
                fresh += 1;
            }
            // Never past half the bound without one but for the turns (E16 M5 T12: a battle
            // held none back before).
            assert!(since[i] - turns <= BOUND / 2, "{seq}");
            sent[i].extend(frames.iter().cloned());
            // The record: from a snapshot on, every frame since; within the bound unless it
            // begins with the newest snapshot, the earlier one beyond it.
            let lines = &sent[i];
            let begins = |at: usize| lines[at..].iter().map(|l| l.len() + 1).sum::<usize>();
            let snapshots: Vec<usize> = (0..lines.len()).filter(|&k| snapshot(&lines[k])).collect();
            let start = snapshots
                .iter()
                .copied()
                .find(|&k| begins(k) <= BOUND)
                .unwrap_or(*snapshots.last().unwrap());
            if let Some(&earlier) = snapshots.iter().rev().find(|&&k| k < start) {
                assert!(begins(earlier) > BOUND);
            }
            let first = u32::try_from(start).unwrap() + 1;
            let expected = record(&session, player, first, &lines[start..]);
            assert_eq!(session.record(player), Some(expected), "{seq}");
        }
    }
    assert!(fresh > 10, "{fresh}");
    assert!(in_battle > 0, "{in_battle}");
}

#[test]
fn a_players_own_rejections_keep_its_record_within_its_bound() {
    // E16 M5 T7b's review: rejections fill a record as the events do.
    let (rules, setup) = duel();
    let mut out = Vec::new();
    let session =
        GameSession::start(rules, &setup, 3, manifest(rules, MAP), options(0), &mut out).unwrap();
    let acting = session.state().turn_group()[0];
    let waiting = PlayerId::new(u8::from(acting.raw() == 0));
    let snapshot = out.iter().find(|o| o.to == waiting).unwrap().frame.len();
    let bound = 2 * snapshot + (4 << 10);
    let bounded = GameOptions {
        record_bytes: bound,
        ..options(0)
    };
    out.clear();
    let mut session =
        GameSession::start(rules, &setup, 3, manifest(rules, MAP), bounded, &mut out).unwrap();
    let (mut fresh, hash) = (0, session.state().state_hash());
    for seq in 0..2_000 {
        out.clear();
        let refused = session.play(waiting, seq, GameCommand::EndTurn {}, &mut out);
        assert!(refused.is_err());
        // Its rejection, then a fresh snapshot past half the bound, to it alone.
        assert!(out.iter().all(|o| o.to == waiting));
        assert!(out[0].frame.starts_with(r#"{"GameRejected":"#));
        fresh += out.len() - 1;
        let record = session.record(waiting).unwrap();
        let mut lines = record.lines().skip(1);
        assert!(lines.next().unwrap().starts_with(r#"{"GameSnapshot":"#));
        let bytes: usize = record.lines().skip(1).map(|l| l.len() + 1).sum();
        assert!(bytes <= bound, "{seq}: {bytes} of {bound}");
    }
    assert!(fresh >= 2, "{fresh}");
    assert_eq!(session.state().state_hash(), hash);
}

#[test]
fn a_players_own_rejections_inside_a_battle_keep_its_record_within_its_bound() {
    // E16 M5 T12 (T7b's second finding): a fresh snapshot inside a battle too, holding it.
    let (rules, setup, replay) = one("duel-s1-d28");
    // The replay's game is endless (E10 decision 26): its players start without a town.
    assert!(replay.endless);
    let start = |bound: usize| {
        let options = GameOptions {
            record_bytes: bound,
            ..options(0)
        };
        let mut out = Vec::new();
        let manifest = manifest(&rules, MAP);
        GameSession::start_endless(&rules, &setup, replay.seed, manifest, options, &mut out)
            .unwrap()
    };
    // The replay up to its first command that opens a battle for a player.
    let to_battle = |session: &mut GameSession<'_>| {
        for (seq, (actor, engine)) in replay.commands.iter().enumerate() {
            let mut out = Vec::new();
            let seq = u32::try_from(seq).unwrap();
            match *actor {
                Actor::Player(player) => session.play(player, seq, command(engine), &mut out),
                Actor::System => session.system(command(engine), &mut out),
            }
            .unwrap();
            let players = (0..=u8::MAX).take(session.state().players());
            if let Some(player) = players
                .map(PlayerId::new)
                .find(|&p| session.state().battle(p).is_some())
            {
                return player;
            }
        }
        panic!("no battle");
    };
    let mut probe = start(usize::MAX);
    let fighting = to_battle(&mut probe);
    let observation = observe(probe.state(), &rules, Viewer::Player(fighting));
    assert!(observation.battle.is_some());
    let message = ServerMessage::GameSnapshot { n: 1, observation };
    let bound = 2 * codec::encode_text(&message).len() + (4 << 10);
    let mut session = start(bound);
    assert_eq!(to_battle(&mut session), fighting);
    let (mut fresh, hash) = (0, session.state().state_hash());
    for seq in 0..2_000 {
        let mut out = Vec::new();
        let refused = session.play(fighting, 1 << 20 | seq, GameCommand::EndTurn {}, &mut out);
        assert!(refused.is_err());
        assert!(out.iter().all(|o| o.to == fighting));
        assert!(out[0].frame.starts_with(r#"{"GameRejected":"#));
        for o in &out[1..] {
            // The fresh snapshot holds the battle: the battle's own `Snapshot` is not resent.
            let m = codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap();
            let ServerMessage::GameSnapshot { observation, .. } = m else {
                panic!("{m:?}");
            };
            assert!(observation.battle.is_some());
            fresh += 1;
        }
        let record = session.record(fighting).unwrap();
        let mut lines = record.lines().skip(1);
        assert!(lines.next().unwrap().starts_with(r#"{"GameSnapshot":"#));
        let bytes: usize = record.lines().skip(1).map(|l| l.len() + 1).sum();
        assert!(bytes <= bound, "{seq}: {bytes} of {bound}");
    }
    assert!(fresh >= 2, "{fresh}");
    assert_eq!(session.state().state_hash(), hash);
}

#[test]
fn a_battle_over_before_its_first_command_is_told_as_it_ended() {
    // E24 M8 T8a: a hero with one of the weakest creature walks into a town with a Castle, whose
    // towers shoot before every stack (`BattleState::start` plays them): the battle starts and ends
    // inside the walk. Its player is told its last view right after the events, as any ended
    // battle's, one snapshot and no other: a client that waits for its battle's snapshot gets it;
    // before, none came. The records are the messages told.
    let (rules, mut setup, replay) = one("towns-siege-s1");
    let creatures = (0..u16::MAX).map_while(|raw| {
        let id = h3_content::CreatureTypeId::from_raw(raw);
        rules.battle().creature(id).map(|c| (c.hit_points, raw, id))
    });
    let (_, _, weakest) = creatures.min().unwrap();
    setup.heroes[0].army = h3_game::HeroArmy::Custom(vec![h3_contracts::ArmyStack {
        slot: 0,
        creature: weakest,
        count: 1,
    }]);
    // The h3m's building bits: a Fort, a Citadel, a Castle (`docs/formats/h3m.md`).
    let castle = h3_game::SlotSet::EMPTY.with(3).with(4).with(5);
    for town in &mut setup.towns {
        town.buildings = h3_game::BuildingsSetup::Custom {
            built: castle,
            forbidden: h3_game::SlotSet::EMPTY,
        };
    }
    let mut out = Vec::new();
    let mut session = GameSession::start(
        &rules,
        &setup,
        1,
        manifest(&rules, MAP),
        options(0),
        &mut out,
    )
    .unwrap();
    out.clear();
    let player = PlayerId::new(0);
    let walk = command(&replay.commands[0].1);
    session.play(player, 1, walk, &mut out).unwrap();
    assert!(session.state().battle(player).is_none());
    let records = [0, 1].map(|p| session.record(PlayerId::new(p)).unwrap());
    let [mine, other] = [0, 1].map(|p| {
        (out.iter())
            .filter(|o| o.to == PlayerId::new(p))
            .map(|o| codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap())
            .collect::<Vec<ServerMessage>>()
    });
    let over = mine.iter().position(|m| {
        matches!(m, ServerMessage::GameEvents { events, .. }
            if events.iter().any(|e| matches!(e, GameEvent::BattleStarted { .. }))
                && events.iter().any(|e| matches!(e, GameEvent::BattleEnded { .. })))
    });
    let over = over.unwrap_or_else(|| panic!("{mine:?}"));
    let Some(ServerMessage::Snapshot { observation, .. }) = mine.get(over + 1) else {
        panic!("no last view: {:?}", mine.get(over + 1));
    };
    assert!(observation.stacks.iter().any(|s| !s.alive));
    let snapshot = |m: &&ServerMessage| matches!(m, ServerMessage::Snapshot { .. });
    assert_eq!(mine.iter().filter(snapshot).count(), 1);
    // The other player, who fights nobody there, is told nothing of it, as before.
    assert_eq!(other.iter().filter(snapshot).count(), 0);
    assert!(matches!(&other[0], ServerMessage::GameEvents { events, .. } if events.is_empty()));
    for (record, told) in records.iter().zip([mine, other]) {
        let (_, messages) = crate::record::read_game(record).unwrap();
        assert!(messages.ends_with(&told));
    }
}
