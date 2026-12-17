//! The server's computer for a human's side (E24 M8 T6c; design-m8 §8.39): `ComputerBot::human`
//! is the original's computer as of a human's side (`h3_battle_ai::Decision::human`, all-seeing
//! whatever the offer's sight, with the facts the session gives): a turn's hero cast, the retreat
//! test's question while the battle may ask, else the stack's action; the question's Cancel the
//! action, its OK the leaving (the Retreat or the offer); the offer's OK the Surrender, its Cancel
//! the Retreat.

use std::fs;

use h3_battle::{BattleSide, Command, LegalCommands};
use h3_battle_ai::{Decision, Leaving, Sight};
use h3_contracts::{PlayerId, RetreatFacts};
use h3_game::{GameState, NoopSink};
use h3_kernel::{Rng, StreamId};
use h3_protocol::session::{Asking, Bot};
use h3_protocol::wire::game::{Computer, GameQuestion};

use super::root;
use crate::whole::ComputerBot;

#[test]
fn the_computer_decides_a_human_side_as_the_originals_decision_for_one() {
    // Player 1's hero attacks player 0's (`taverns-surrenders-s1`'s fourth command): the
    // defender, a human's, acts first and would retreat.
    let file = root().join("fixtures/replays/adventure/taverns-surrenders-s1.toml");
    let replay = h3_files::adventure::parse_replay(&fs::read_to_string(file).unwrap()).unwrap();
    let ids: Vec<String> = replay
        .header
        .packs
        .iter()
        .map(|(id, _)| id.clone())
        .collect();
    let rules =
        h3_files::adventure::load_rules(&root().join("packs"), &ids, &replay.header.profile)
            .unwrap();
    let (_, import) = h3_files::adventure::load_map(&root(), &replay.map.path, &rules).unwrap();
    let setup = replay.setup(&import).unwrap();
    let mut state = GameState::new(&rules, &setup, replay.seed).unwrap();
    for (actor, command) in replay.commands[..=3].iter().cloned() {
        h3_game::apply(&mut state, &rules, actor, command, &mut NoopSink).unwrap();
    }
    let player = PlayerId::new(0);
    // Facts the session would give for a hero worth keeping (the battle keeps a human side's
    // default, which never retreats).
    let facts = RetreatFacts {
        experience: 5000,
        artifacts: 0,
        tavern: true,
        wanted: false,
    };
    let battle = state.battle(player).unwrap();
    let (battle, ruleset, side) = (battle.state(), rules.battle(), BattleSide::Defender);
    assert_eq!(battle.side_to_act(), Some(side));
    let mut legal = LegalCommands::new();
    h3_battle::legal_commands(battle, ruleset, side, &mut legal);
    let stream = Rng::for_stream(7, StreamId::AGENT);
    // A fresh computer for each asking, the offer's fair sight: Auto Combat is all-seeing.
    let human = |facts, asking| {
        let mut bot = ComputerBot {
            kind: Computer::Fair,
            rng: stream.clone(),
        };
        bot.human(battle, ruleset, (side, facts), &legal, asking)
    };
    let decision = Decision::new(battle, ruleset, side, Sight::AllSeeing, &stream).unwrap();
    let decision = decision.human().facts(facts);
    // A turn: the hero's cast, then the retreat test, whose yes is the question while the battle
    // may ask; else the stack's action (the same draws).
    let turn = |may_ask| Asking::Turn {
        cast: true,
        may_ask,
    };
    let mut rng = stream.clone();
    assert_eq!(decision.hero_cast(&mut rng), None);
    assert!(decision.retreat_test(&mut rng), "the side would retreat");
    assert_eq!(human(facts, turn(true)), Err(GameQuestion::Retreat {}));
    // With the battle's default facts no question comes.
    assert!(human(RetreatFacts::default(), turn(true)).is_ok());
    // Without the question: the stack's action, never a leaving.
    let action = decision.action(&mut rng);
    assert!(
        !matches!(action, Command::Retreat | Command::Surrender),
        "{action:?}"
    );
    assert_eq!(human(facts, turn(false)), Ok(action));
    // The answers: the question's Cancel the action (no test drawn), its OK the leaving.
    let answer = |asked, ok| Asking::Answer { asked, ok };
    let retreat = GameQuestion::Retreat {};
    let cancel = decision.action(&mut stream.clone());
    assert_eq!(human(facts, answer(retreat, false)), Ok(cancel));
    assert_eq!(decision.leaving(), Leaving::Retreat);
    assert_eq!(human(facts, answer(retreat, true)), Ok(Command::Retreat));
    let offer = GameQuestion::Offer { price: 1 };
    assert_eq!(human(facts, answer(offer, true)), Ok(Command::Surrender));
    assert_eq!(human(facts, answer(offer, false)), Ok(Command::Retreat));
}
