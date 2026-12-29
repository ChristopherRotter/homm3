//! The env with open decisions (E08 T14b, action encoding v2): a Cartographer's offer opens as
//! its visitor's owner's decision, the entry mask then allows its two answers alone, each with
//! tile 0 alone, the answers step through the env, a fork carries the open decision, the
//! random agent answers, and a replay records the answers and the game's difficulty.

use h3_game::{Answer, Consent, DecisionView, GameEvent, GameSetupError};

use super::*;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The duel with [`chart_setup`]'s Cartographers at `difficulty`, seed 1, and the tile of the
/// Cartographer beside red's hero in slot 0.
fn chart_env(difficulty: u8) -> (AdventureEnv, u32) {
    let setup = chart_setup(&FAITHFUL, difficulty);
    let chart = charts(&setup)[0];
    let env = AdventureEnv::new(FAITHFUL.clone(), setup, 1, 0)
        .unwrap()
        .endless();
    let tile = tile_index(env.state(), chart).unwrap();
    (env, tile)
}

/// [`chart_env`] after red's hero in slot 0 entered its Cartographer: the step's events.
fn entered(env: &mut AdventureEnv, tile: u32) -> Vec<GameEvent> {
    let mut events = Vec::new();
    env.step_with(RED, Action::move_to(0, tile), &mut events)
        .unwrap();
    events
}

pub(super) fn legal_entries(env: &AdventureEnv, player: PlayerId) -> Vec<usize> {
    let mut mask = [false; ENTRY_COUNT];
    env.legal_mask(player, &mut mask);
    (0..ENTRY_COUNT).filter(|&e| mask[e]).collect()
}

/// The tiles of each entry's tile mask (one past the last entry too).
fn legal_tiles(env: &AdventureEnv, player: PlayerId) -> Vec<Vec<u32>> {
    let mut tiles = Vec::new();
    (0..=ENTRY_COUNT)
        .map(|entry| {
            env.tile_mask(player, entry, &mut tiles);
            (0u32..)
                .zip(&tiles)
                .filter(|&(_, &t)| t)
                .map(|(i, _)| i)
                .collect()
        })
        .collect()
}

/// Decoding and encoding agree: `EndTurn` and the answers with tile 0 alone, each
/// legal move by its hero's slot and destination along the query's path; a move of another
/// player's hero, without a step or off the map names no action of the player.
#[test]
fn actions_and_commands_round_trip() {
    let e = env(1, 0);
    let (state, rules) = (e.state(), e.rules());
    for (action, command) in [
        (Action::end_turn(), GameCommand::EndTurn),
        (
            Action::accept(),
            GameCommand::Answer(Answer::Offer(Consent::Accept)),
        ),
        (
            Action::decline(),
            GameCommand::Answer(Answer::Offer(Consent::Decline)),
        ),
    ] {
        assert_eq!(
            action::decode(state, rules, RED, action),
            Some(command.clone())
        );
        let Action::Adventure(map) = action else {
            panic!("{action:?} is no map action")
        };
        let off = Action::map(map.entry, 77);
        assert_eq!(action::decode(state, rules, RED, off), None);
        assert_eq!(action::encode(state, rules, RED, &command), Some(action));
    }
    let past = Action::map(ENTRY_COUNT, 0);
    assert_eq!(action::decode(state, rules, RED, past), None);
    let mut tiles = Vec::new();
    let mut moves = 0;
    for slot in 0..HERO_SLOTS {
        e.tile_mask(RED, MOVE_BASE + slot, &mut tiles);
        for tile in (0u32..).zip(&tiles).filter(|&(_, &t)| t).map(|(i, _)| i) {
            let action = Action::move_to(slot, tile);
            let command = action::decode(state, rules, RED, action).unwrap();
            assert_eq!(action::encode(state, rules, RED, &command), Some(action));
            moves += 1;
        }
    }
    assert!(moves > 2, "{moves}");
    let blue = hero_in_slot(state, BLUE, 0).unwrap();
    let red = hero_in_slot(state, RED, 1).unwrap();
    let at = state.adventure().hero(red).unwrap().pos;
    let off = h3_adventure::Pos::new(36, at.y, at.level);
    for (hero, path) in [(blue, vec![at]), (red, Vec::new()), (red, vec![off])] {
        let command = GameCommand::Adventure(AdventureCommand::MoveHero { hero, path });
        assert_eq!(action::encode(state, rules, RED, &command), None);
    }
}

// covers: GAM-DEC-001
/// While red's offer is open its answers are its only legal entries, each with tile 0 alone;
/// `EndTurn` and moves are refused, blue has nothing; a fork carries the decision, and each
/// answer steps through the env and gives the masks back.
#[test]
fn an_open_offer_is_answered_through_the_env() {
    let (mut env, tile) = chart_env(h3_game::DEFAULT_DIFFICULTY);
    let hero = hero_in_slot(env.state(), RED, 0).unwrap();
    let home = env.state().adventure().hero(hero).unwrap().pos;
    let mut tiles = Vec::new();
    env.tile_mask(RED, MOVE_BASE, &mut tiles);
    assert!(tiles[tile as usize]);
    let events = entered(&mut env, tile);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, GameEvent::OfferOpened { player: RED, .. })),
        "{events:?}"
    );
    let offer = env
        .observation(RED)
        .decision
        .unwrap()
        .offer()
        .unwrap()
        .clone();
    assert_eq!(offer.price().len(), 1);
    assert_eq!(env.observation(BLUE).decision, None);
    assert_eq!(legal_entries(&env, RED), [ACCEPT, DECLINE]);
    for (entry, tiles) in legal_tiles(&env, RED).into_iter().enumerate() {
        let answer = entry == ACCEPT || entry == DECLINE;
        assert_eq!(tiles, if answer { vec![0] } else { Vec::new() }, "{entry}");
    }
    assert_eq!(legal_entries(&env, BLUE), []);
    assert!(legal_tiles(&env, BLUE).iter().all(Vec::is_empty));
    assert_eq!(env.to_move().collect::<Vec<_>>(), [Seat::Player(RED)]);
    let (hash, steps) = (env.state_hash(), env.steps());
    let open = Err(StepError::Rejected(GameCommandError::DecisionOpen));
    assert_eq!(env.step(RED, Action::end_turn()), open);
    let back = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero,
        path: vec![home],
    });
    assert_eq!(env.step_command(RED, back, &mut h3_game::NoopSink), open);
    let home = tile_index(env.state(), home).unwrap();
    assert!(env.step(RED, Action::move_to(0, home)).is_err());
    assert_eq!(
        env.step(BLUE, Action::accept()),
        Err(StepError::Rejected(GameCommandError::NoDecision))
    );
    assert_eq!((env.state_hash(), env.steps()), (hash, steps));
    // A fork during the decision: it declines, its parent is still asked, then accepts.
    let mut fork = env.fork();
    assert_eq!(
        fork.observation(RED).decision,
        Some(DecisionView::Offer {
            offer: offer.clone(),
            guards: None,
            asking: None,
            experience: 0,
        })
    );
    let mut declined = Vec::new();
    fork.step_with(RED, Action::decline(), &mut declined)
        .unwrap();
    assert!(declined.iter().any(|e| matches!(
        e,
        GameEvent::OfferAnswered {
            accepted: false,
            ..
        }
    )));
    assert_eq!(env.state_hash(), hash);
    assert_eq!(
        env.observation(RED).decision,
        Some(DecisionView::Offer {
            offer: offer.clone(),
            guards: None,
            asking: None,
            experience: 0,
        })
    );
    let gold = offer.price()[0].0.index();
    let before = env.observation(RED).treasury[gold];
    let mut accepted = Vec::new();
    let off = Action::map(ACCEPT, 5);
    assert_eq!(env.step(RED, off), Err(StepError::InvalidAction));
    env.step_with(RED, Action::accept(), &mut accepted).unwrap();
    assert!(
        accepted
            .iter()
            .any(|e| matches!(e, GameEvent::ResourcePaid { amount: 1000, .. }))
    );
    assert_eq!(env.observation(RED).treasury[gold], before - 1000);
    assert_eq!(fork.observation(RED).treasury[gold], before);
    for e in [&mut env, &mut fork] {
        assert_eq!(e.observation(RED).decision, None);
        assert_eq!(legal_entries(e, RED)[0], END_TURN);
        assert!(!legal_tiles(e, RED)[MOVE_BASE].is_empty());
        assert_eq!(
            e.step(RED, Action::decline()).unwrap_err(),
            StepError::Rejected(GameCommandError::NoDecision)
        );
    }
    assert_ne!(env.state_hash(), fork.state_hash());
    assert_eq!(env.observation(RED).adventure.bought, [offer.object_type]);
    assert_eq!(fork.observation(RED).adventure.bought, []);
}

// covers: ADV-VIS-001
/// At impossible difficulty red has no gold: the offer does not open and the masks stay.
#[test]
fn an_offer_its_treasury_cannot_pay_opens_no_decision() {
    let (mut env, tile) = chart_env(4);
    let events = entered(&mut env, tile);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, GameEvent::OfferRefused { player: RED, .. }))
    );
    assert_eq!(env.observation(RED).decision, None);
    assert_eq!(legal_entries(&env, RED)[0], END_TURN);
    assert!(!legal_entries(&env, RED).contains(&ACCEPT));
}

/// The random agent answers an open decision, either way, from its own stream; a rollout plays
/// on through it.
#[test]
fn the_random_agent_answers_an_open_decision() {
    let (mut env, tile) = chart_env(h3_game::DEFAULT_DIFFICULTY);
    entered(&mut env, tile);
    let answers: Vec<Action> = (0..16)
        .map(|seed| choose(&env, RED, &mut Rng::for_stream(seed, StreamId::AGENT)))
        .collect();
    for answer in [Action::accept(), Action::decline()] {
        assert!(answers.contains(&answer), "{answers:?}");
    }
    assert!(
        answers
            .iter()
            .all(|&a| a == Action::accept() || a == Action::decline())
    );
    let played = random_rollout(&mut env, 3, 20);
    assert_eq!(played.steps, 20);
    assert_eq!(env.observation(RED).decision, None);
}

/// The difficulty is chosen at a reset and kept by later ones; one the rules do not have is the
/// setup's error and leaves the env as it was.
#[test]
fn a_reset_chooses_the_difficulty() {
    let mut e = env(1, 0);
    assert_eq!(e.difficulty(), h3_game::DEFAULT_DIFFICULTY);
    let normal = e.observation(RED).treasury;
    e.reset_with_difficulty(2, 0).unwrap();
    let easy = GameSetup {
        difficulty: 0,
        ..GameSetup::clone(&DUEL_SETUP)
    };
    assert_eq!(
        e.state(),
        &GameState::new(&FAITHFUL, &easy, 2).unwrap().endless()
    );
    assert_eq!(e.difficulty(), 0);
    let total = |treasury: Vec<u32>| treasury.iter().sum::<u32>();
    assert!(total(e.observation(RED).treasury) > total(normal.clone()));
    e.step(RED, Action::end_turn()).unwrap();
    e.reset(1).unwrap();
    assert_eq!((e.difficulty(), e.steps()), (0, 0));
    assert_eq!(
        e.state(),
        &GameState::new(&FAITHFUL, &easy, 1).unwrap().endless()
    );
    let hash = e.state_hash();
    assert_eq!(
        e.reset_with_difficulty(3, 5),
        Err(GameSetupError::Difficulty(5))
    );
    assert_eq!((e.state_hash(), e.difficulty()), (hash, 0));
    e.reset_with_difficulty(1, 0).unwrap();
    assert_eq!(e.state_hash(), hash);
    e.reset_with_difficulty(1, h3_game::DEFAULT_DIFFICULTY)
        .unwrap();
    assert_eq!(e.observation(RED).treasury, normal);
}

/// A game with answers at easy difficulty, recorded command by command, verifies at the
/// replay's difficulty against the map's import (normal); another difficulty is another game,
/// one the rules do not have the setup's error. The random agent's record keeps its difficulty.
#[test]
fn a_replay_records_the_answers_and_the_difficulty() {
    let setup = chart_setup(&FAITHFUL, 0);
    let charts = charts(&setup);
    let mut env = AdventureEnv::new(FAITHFUL.clone(), Arc::clone(&setup), 1, 0)
        .unwrap()
        .endless();
    let mut commands = Vec::new();
    let mut play = |env: &mut AdventureEnv, player, action| {
        let (_, command) = env
            .step_decoded(player, action, &mut h3_game::NoopSink)
            .unwrap();
        commands.push((Actor::Player(player), command));
    };
    let red_chart = tile_index(env.state(), charts[0]).unwrap();
    play(&mut env, RED, Action::move_to(0, red_chart));
    play(&mut env, RED, Action::accept());
    play(&mut env, RED, Action::end_turn());
    let blue_chart = tile_index(env.state(), charts[1]).unwrap();
    play(&mut env, BLUE, Action::move_to(0, blue_chart));
    play(&mut env, BLUE, Action::decline());
    let answers =
        [Consent::Accept, Consent::Decline].map(|c| GameCommand::Answer(Answer::Offer(c)));
    assert_eq!(
        commands.iter().filter(|(_, c)| answers.contains(c)).count(),
        2
    );
    let mut replay = replay::Replay {
        networked: false,
        header: replay::ReplayHeader::current(&FAITHFUL),
        map: duel_map(),
        seed: 1,
        difficulty: 0,
        players: Vec::new(),
        endless: true, // the env's fixtures' switch (E10 decision 26)
        commands,
        checkpoint_every: 2,
        checkpoints: Vec::new(),
        final_day: env.day(),
        final_hash: env.state_hash(),
    };
    let imported = GameSetup {
        difficulty: h3_game::DEFAULT_DIFFICULTY,
        ..GameSetup::clone(&setup)
    };
    let mut state = replay.new_game(&FAITHFUL, &setup).unwrap();
    for (i, (actor, command)) in replay.commands.iter().enumerate() {
        apply(
            &mut state,
            &FAITHFUL,
            *actor,
            command.clone(),
            &mut h3_game::NoopSink,
        )
        .unwrap();
        if (i + 1) % 2 == 0 {
            replay.checkpoints.push(state.state_hash());
        }
    }
    assert_eq!(replay.verify(&FAITHFUL, &duel_map(), &imported), Ok(()));
    let mut normal = replay.clone();
    normal.difficulty = h3_game::DEFAULT_DIFFICULTY;
    assert!(matches!(
        normal.verify(&FAITHFUL, &duel_map(), &imported),
        Err(replay::ReplayError::HashMismatch { step: 2, .. })
    ));
    normal.difficulty = 9;
    assert_eq!(
        normal.verify(&FAITHFUL, &duel_map(), &imported),
        Err(replay::ReplayError::Setup(GameSetupError::Difficulty(9)))
    );
    let options = replay::RecordOptions {
        seed: 2,
        agent_seed: 3,
        max_days: 0,
        max_steps: 12,
        checkpoint_every: 4,
        endless: true,
    };
    let random = replay::Replay::record_random(&FAITHFUL, setup, duel_map(), options).unwrap();
    assert_eq!(random.difficulty, 0);
    assert_eq!(random.verify(&FAITHFUL, &duel_map(), &imported), Ok(()));
}

/// The duel with [`beside`]'s objects of `key`, seed 1, after red's hero in slot 0 entered its
/// own (E08 T63a).
fn visited(key: &str) -> AdventureEnv {
    let setup = beside(&FAITHFUL, h3_game::DEFAULT_DIFFICULTY, key);
    let at = charts(&setup)[0];
    let mut env = AdventureEnv::new(FAITHFUL.clone(), setup, 1, 0)
        .unwrap()
        .endless();
    let tile = tile_index(env.state(), at).unwrap();
    entered(&mut env, tile);
    env
}

/// Each legal entry of `player` decodes to the legal answer of its role, which encodes back to
/// it, with tile 0 alone; the entries are those of the listed answers.
fn check_answers(env: &AdventureEnv, player: PlayerId) {
    let (state, rules) = (env.state(), env.rules());
    let listed = legal_commands(state, rules, Actor::Player(player));
    let mut entries: Vec<usize> = listed
        .iter()
        .map(|command| match command {
            GameCommand::Answer(answer) => answer_entry(*answer).unwrap(),
            other => panic!("{other:?} listed with a decision open"),
        })
        .collect();
    entries.sort_unstable();
    assert_eq!(legal_entries(env, player), entries);
    let tiles = legal_tiles(env, player);
    for &entry in &entries {
        assert_eq!(tiles[entry], [0], "{entry}");
        let action = Action::map(entry, 0);
        let command = action::decode(state, rules, player, action).unwrap();
        assert!(listed.contains(&command), "{entry}: {command:?}");
        assert_eq!(action::encode(state, rules, player, &command), Some(action));
    }
}

// covers: GAM-DEC-005, GAM-DEC-006
/// E08 T63a (encoding v5): a University's purchases are answered by their slots' entries and its
/// leaving by `DECLINE`; a purchase keeps it open. An Arena's two skills by `FIRST` and `SECOND`;
/// an entry of no listed answer decodes to an answer the game rejects.
#[test]
fn increment_7s_decisions_are_answered_through_the_env() {
    let mut env = visited("base:university");
    let visit = env.state().university(RED).unwrap().clone();
    assert!(matches!(
        env.observation(RED).decision,
        Some(DecisionView::University { .. })
    ));
    check_answers(&env, RED);
    let entries = legal_entries(&env, RED);
    let buys: Vec<usize> = entries.iter().copied().filter(|&e| e >= BUY_BASE).collect();
    assert_eq!(entries[0], DECLINE);
    assert!(!buys.is_empty(), "{visit:?}");
    // An entry of a slot that is not open is the purchase, which the game refuses.
    let closed = (BUY_BASE..BUILD_BOAT).find(|e| !buys.contains(e));
    if let Some(entry) = closed {
        let (state, rules) = (env.state(), env.rules());
        let command = action::decode(state, rules, RED, Action::map(entry, 0)).unwrap();
        let slot = u8::try_from(entry - BUY_BASE).unwrap();
        let buy = Answer::University(h3_game::UniversityAnswer::Buy(slot));
        assert_eq!(command, GameCommand::Answer(buy));
        let refused = env.step(RED, Action::map(entry, 0));
        assert!(
            matches!(refused, Err(StepError::Rejected(_))),
            "{refused:?}"
        );
    }
    env.step(RED, Action::map(buys[0], 0)).unwrap();
    assert!(env.state().university(RED).is_some());
    check_answers(&env, RED);
    env.step(RED, Action::decline()).unwrap();
    assert!(!env.state().has_decision(RED));
    // The Arena: its two answers, `FIRST` the first skill; `DECLINE` is no answer of it.
    let mut env = visited("base:arena");
    assert!(env.state().choice(RED).is_some());
    check_answers(&env, RED);
    assert_eq!(legal_entries(&env, RED), [FIRST, SECOND]);
    let (state, rules) = (env.state(), env.rules());
    let decline = action::decode(state, rules, RED, Action::decline()).unwrap();
    assert_eq!(
        decline,
        GameCommand::Answer(Answer::Offer(Consent::Decline))
    );
    let refused = env.step(RED, Action::decline());
    assert!(
        matches!(refused, Err(StepError::Rejected(_))),
        "{refused:?}"
    );
    let attack = env.state().hero(visit.hero).unwrap().primary[0];
    env.step(RED, Action::first()).unwrap();
    assert_eq!(env.state().hero(visit.hero).unwrap().primary[0], attack + 2);
    // A purchase of a slot past the encoding's has no entry.
    let far = Answer::University(h3_game::UniversityAnswer::Buy(4));
    assert_eq!(answer_entry(far), None);
}

/// The stack in `slot` of red's hero in slot 0.
fn count_at(env: &AdventureEnv, slot: u8) -> Option<(h3_content::CreatureTypeId, u32)> {
    let hero = hero_in_slot(env.state(), RED, 0).unwrap();
    let army = &env.state().adventure().hero(hero).unwrap().army;
    let stack = army.iter().find(|stack| stack.slot == slot)?;
    Some((stack.creature, stack.count))
}

// covers: GAM-DEC-011, GAM-DEC-012, GAM-DEC-013
/// E08 T135a (encoding v17): a market's trades of one lot by their pairs' entries, its sales of
/// one lot for gold by their slots', its purchases in gold by their entries'; an Altar's all by
/// its kind's entry; a Hill Fort's upgrades by their slots' and its `All`: each the listed answer,
/// which encodes back to its entry, while another lot, resource or set encodes to none.
#[test]
fn increment_14s_trades_and_services_are_answered_through_the_env() {
    let resource = h3_content::ResourceId::from_raw;
    let (wood, mercury, gold) = (resource(0), resource(1), resource(6));
    let none = |env: &AdventureEnv, answer| {
        let command = GameCommand::Answer(Answer::Market(answer));
        action::encode(env.state(), env.rules(), RED, &command)
    };
    // A Trading Post: the duel's treasury pays a lot of each of the 42 pairs.
    let mut env = visited("base:trading_post");
    check_answers(&env, RED);
    let pairs: Vec<usize> = (MARKET_TRADE..MARKET_SELL).collect();
    assert_eq!(legal_entries(&env, RED), [vec![DECLINE], pairs].concat());
    let before = env.state().treasury(RED).unwrap().to_vec();
    env.step(RED, Action::map(MARKET_TRADE, 0)).unwrap();
    let after = env.state().treasury(RED).unwrap();
    assert!(after[0] < before[0] && after[1] > before[1], "{after:?}");
    assert!(env.state().market(RED).is_some());
    check_answers(&env, RED);
    let two = h3_game::MarketAnswer::Trade {
        give: wood,
        take: mercury,
        lots: 2,
    };
    assert_eq!(none(&env, two), None);
    // A Freelancer's Guild: a lot of each stack for gold.
    let mut env = visited("ab:freelancers_guild");
    check_answers(&env, RED);
    assert_eq!(
        legal_entries(&env, RED),
        [DECLINE, MARKET_SELL, MARKET_SELL + 1]
    );
    let (pikeman, pikemen) = count_at(&env, 0).unwrap();
    let gold_before = env.state().treasury(RED).unwrap()[gold.index()];
    env.step(RED, Action::map(MARKET_SELL, 0)).unwrap();
    assert_eq!(count_at(&env, 0), Some((pikeman, pikemen - 1)));
    assert!(env.state().treasury(RED).unwrap()[gold.index()] > gold_before);
    check_answers(&env, RED);
    let for_wood = h3_game::MarketAnswer::Sell {
        slot: 0,
        take: wood,
        lots: 1,
    };
    assert_eq!(none(&env, for_wood), None);
    // A Black Market: each of its seven entries in gold; one bought is listed no more.
    let mut env = visited("base:black_market");
    check_answers(&env, RED);
    let entries: Vec<usize> = (MARKET_BUY..ALTAR_ARTIFACTS).collect();
    assert_eq!(legal_entries(&env, RED), [vec![DECLINE], entries].concat());
    let in_wood = h3_game::MarketAnswer::Buy {
        entry: 0,
        pay: wood,
    };
    assert_eq!(none(&env, in_wood), None);
    env.step(RED, Action::map(MARKET_BUY, 0)).unwrap();
    assert!(!legal_entries(&env, RED).contains(&MARKET_BUY));
    check_answers(&env, RED);
    // An Altar: the duel's Castle hero sacrifices artifacts alone, its two at once.
    let mut env = visited("base:altar_of_sacrifice");
    check_answers(&env, RED);
    assert_eq!(legal_entries(&env, RED), [DECLINE, ALTAR_ARTIFACTS]);
    let (state, rules) = (env.state(), env.rules());
    let other = h3_game::AltarAnswer::Artifacts(h3_game::AltarPlaces::NONE);
    let other = GameCommand::Answer(Answer::Altar(other));
    assert_eq!(action::encode(state, rules, RED, &other), None);
    env.step(RED, Action::map(ALTAR_ARTIFACTS, 0)).unwrap();
    assert!(!legal_entries(&env, RED).contains(&ALTAR_ARTIFACTS));
    // A Hill Fort: both stacks upgrade within the treasury, then nothing is left to upgrade.
    let mut env = visited("base:hill_fort");
    check_answers(&env, RED);
    let upgrades = [
        DECLINE,
        HILL_FORT_UPGRADE,
        HILL_FORT_UPGRADE + 1,
        HILL_FORT_ALL,
    ];
    assert_eq!(legal_entries(&env, RED), upgrades);
    env.step(RED, Action::map(HILL_FORT_ALL, 0)).unwrap();
    assert_eq!(legal_entries(&env, RED), [DECLINE]);
    check_answers(&env, RED);
}

// covers: GAM-DEC-011, GAM-DEC-012, GAM-DEC-013
/// E08 T135a (encoding v17): with no open decision a trade's or service's entry is illegal and
/// decodes to the answer it names (the trade of one lot of its pair, the sale and the purchase in
/// gold, the upgrade of its slot, `All`) or an Altar's empty sacrifice, which the game rejects.
#[test]
fn an_entry_of_no_listed_trade_or_service_decodes_to_the_answer_it_names() {
    let mut env = env(1, 0);
    let resource = h3_content::ResourceId::from_raw;
    let gold = resource(6);
    let named = [
        (
            MARKET_TRADE + 41,
            Answer::Market(h3_game::MarketAnswer::Trade {
                give: gold,
                take: resource(5),
                lots: 1,
            }),
        ),
        (
            MARKET_SELL + 6,
            Answer::Market(h3_game::MarketAnswer::Sell {
                slot: 6,
                take: gold,
                lots: 1,
            }),
        ),
        (
            MARKET_BUY + 6,
            Answer::Market(h3_game::MarketAnswer::Buy {
                entry: 6,
                pay: gold,
            }),
        ),
        (
            ALTAR_ARTIFACTS,
            Answer::Altar(h3_game::AltarAnswer::Artifacts(h3_game::AltarPlaces::NONE)),
        ),
        (
            ALTAR_CREATURES,
            Answer::Altar(h3_game::AltarAnswer::Creatures([0; 7])),
        ),
        (
            HILL_FORT_UPGRADE + 6,
            Answer::HillFort(h3_game::HillFortAnswer::Upgrade(6)),
        ),
        (
            HILL_FORT_ALL,
            Answer::HillFort(h3_game::HillFortAnswer::All),
        ),
    ];
    let mut tiles = Vec::new();
    for (entry, answer) in named {
        let (state, rules) = (env.state(), env.rules());
        assert!(!legal_entries(&env, RED).contains(&entry));
        action::tile_mask(state, rules, RED, entry, &mut tiles);
        assert!(!tiles.contains(&true), "{entry}");
        let command = action::decode(state, rules, RED, Action::map(entry, 0));
        assert_eq!(command, Some(GameCommand::Answer(answer)), "{entry}");
        let refused = env.step(RED, Action::map(entry, 0));
        assert!(
            matches!(refused, Err(StepError::Rejected(_))),
            "{entry}: {refused:?}"
        );
    }
}
