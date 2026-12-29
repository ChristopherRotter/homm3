//! A quest's question as the game opens and settles it (E12 T15a; ADR-0017 points 6 and 10, E12
//! decision 52): a resources mission's amounts are its price, checked before it opens (unpaid, the
//! visit's text and no refusal) and paid at its acceptance, before the completion. Since E12 T15b
//! a Quest Guard's too, whose completion takes it off the map (ADV-QST-007). Since E12 T20 the
//! property over random visits of both (E12's increment 2 design note §34, criterion 6).

use alloc::boxed::Box;

use h3_adventure::{
    AdventureCommand, AdventureEvent, AdventureEventKind, Holds, Mission, ObjectSetup, OfferKind,
    QuestSetup, QuestText, RewardRecord, Viewers,
};
use h3_heroes::HeroReward;
use proptest::prelude::*;

use super::decisions::{
    ACCEPT, BLUE, CLOSE, DECLINE, GOLD, RED, after_steps, move_hero, play, revisit,
};
use super::rewards::{AT, HERO, game, gold, reward_at};
use super::*;

/// A Seer's Hut at [`AT`] whose mission asks for `amount` gold, with this reward.
fn hut(rules: &GameRuleset, amount: u32, reward: Option<RewardRecord>) -> GameState {
    quest_at(rules, "t:seer", amount, reward)
}

/// A quest object of type `k` at [`AT`] whose mission asks for `amount` gold, with this reward.
fn quest_at(rules: &GameRuleset, k: &str, amount: u32, reward: Option<RewardRecord>) -> GameState {
    let holds = Holds::Quest(Box::new(QuestSetup {
        mission: Mission::Resources(vec![(GOLD, amount)]),
        deadline: None,
        reward,
    }));
    game(rules, reward_at(rules, k, holds))
}

/// What the hut told red.
fn shown(rules: &GameRuleset, shown: QuestText) -> GameEvent {
    GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::QuestShown {
            hero: HERO,
            object_type: rules.adventure().object_type_by_key("t:seer").unwrap(),
            anchor: AT,
            shown,
        },
        seen_by: Viewers::NONE.with(RED),
    })
}

/// The adventure's and the decision's events of `events`: the step's and the movement's left out,
/// and the seer a hut's first visit tells (ADV-QST-014: `quest_log.rs`).
fn told(events: Vec<GameEvent>) -> Vec<GameEvent> {
    let mut events = after_steps(events);
    events.retain(|event| {
        !matches!(
            event,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectKnown { .. },
                ..
            })
        )
    });
    events
}

// covers: ADV-QST-004, GAM-DEC-001
#[test]
fn a_quest_s_resources_are_its_question_s_price_paid_at_its_acceptance() {
    let rules = rules();
    let seer = rules.adventure().object_type_by_key("t:seer").unwrap();
    // 2 000 gold pay 1 500: the proposal, then the question with its price and its reward.
    let gold_reward = RewardRecord {
        resources: vec![(GOLD, 100)],
        ..RewardRecord::default()
    };
    let mut state = hut(&rules, 1500, Some(gold_reward.clone()));
    let events = told(play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap());
    let opened = GameEvent::OfferOpened {
        player: RED,
        hero: HERO,
        object_type: seer,
        anchor: AT,
    };
    assert_eq!(events, [shown(&rules, QuestText::Proposal), opened]);
    let offer = state.decision(RED).unwrap().clone();
    assert_eq!(
        offer.kind,
        OfferKind::Quest {
            reward: Some(Box::new(gold_reward)),
            price: vec![(GOLD, 1500)],
        }
    );
    // The open question is hashed with its price and its reward, or its want of one.
    let mut declined = state.clone();
    play(&mut declined, &rules, RED, DECLINE).unwrap();
    assert_ne!(state.state_hash(), declined.state_hash());
    let mut bare = hut(&rules, 1500, None);
    play(&mut bare, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_ne!(state.state_hash(), bare.state_hash());
    // Accepted: the price paid, then the completion and the reward; the quest held no more.
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    let paid = events
        .iter()
        .position(|e| {
            *e == GameEvent::ResourcePaid {
                player: RED,
                resource: GOLD,
                amount: 1500,
            }
        })
        .unwrap();
    let done = events
        .iter()
        .position(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::QuestCompleted { .. },
                    ..
                })
            )
        })
        .unwrap();
    assert!(paid < done, "{events:?}");
    assert_eq!(gold(&state), 600);
    assert!(!state.adventure().quest(0).unwrap().held);
    // 2 000 gold do not pay 5 000: the proposal alone, no question and no refusal; at the
    // revisit the progress text.
    let mut state = hut(&rules, 5000, None);
    let events = told(play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap());
    assert_eq!(events, [shown(&rules, QuestText::Proposal)]);
    assert!(!state.has_decision(RED));
    let events = told(play(&mut state, &rules, RED, revisit(0)).unwrap());
    assert_eq!(events, [shown(&rules, QuestText::Progress { missing: 1 })]);
    assert!(!state.has_decision(RED));
    assert_eq!(gold(&state), 2000);
}

// covers: ADV-QST-007, GAM-DEC-001
#[test]
fn a_quest_guard_s_price_is_paid_then_it_leaves_the_map_and_its_tile_is_open() {
    let rules = rules();
    let guard = rules
        .adventure()
        .object_type_by_key("t:quest_guard")
        .unwrap();
    // From beside it: the proposal, then the question with its price and no reward.
    let mut state = quest_at(&rules, "t:quest_guard", 1500, None);
    let before = state.adventure().hero(HERO).unwrap().pos;
    let events = told(play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap());
    let opened = GameEvent::OfferOpened {
        player: RED,
        hero: HERO,
        object_type: guard,
        anchor: AT,
    };
    let proposal = GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::QuestShown {
            hero: HERO,
            object_type: guard,
            anchor: AT,
            shown: QuestText::Proposal,
        },
        seen_by: Viewers::NONE.with(RED),
    });
    assert_eq!(events, [proposal, opened]);
    let kind = &state.decision(RED).unwrap().kind;
    let price = OfferKind::Quest {
        reward: None,
        price: vec![(GOLD, 1500)],
    };
    assert_eq!(*kind, price);
    // Accepted: the price paid, the completion, then the guard off the map; the hero stays.
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    let at = |wanted: fn(&GameEvent) -> bool| events.iter().position(wanted).unwrap();
    let paid = at(|e| matches!(e, GameEvent::ResourcePaid { amount: 1500, .. }));
    let done = at(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::QuestCompleted { .. },
                ..
            })
        )
    });
    let gone = at(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. },
                ..
            })
        )
    });
    assert!(paid < done && done < gone, "{events:?}");
    assert_eq!(gold(&state), 500);
    assert!(state.adventure().is_removed(0));
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, before);
    // Its tile is open: the hero steps onto it.
    play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, AT);
}

/// The property's Quest Guard, below the Seer's Hut at [`AT`]: beside blue's hero at (2, 2).
const GUARD: Pos = Pos::new(1, 2, 0);

/// A mission each hero meets or not (the heroes' level, red's nine Imps, the treasuries' 2 000
/// gold, a player): the property's strategy below.
fn mission() -> impl Strategy<Value = Mission> {
    prop_oneof![
        Just(Mission::Level(1)),
        prop_oneof![Just(500u32), Just(3000)]
            .prop_map(|gold| Mission::Resources(vec![(GOLD, gold)])),
        (1u32..=9).prop_map(|count| Mission::Creatures(vec![(IMP, count)])),
        prop_oneof![Just(RED), Just(BLUE)].prop_map(Mission::Player),
    ]
}

/// A Seer's reward of one part: none, 100 gold or three Imps (no experience: no level-up).
fn reward() -> impl Strategy<Value = Option<RewardRecord>> {
    prop_oneof![
        Just(None),
        Just(Some(RewardRecord {
            resources: vec![(GOLD, 100)],
            ..RewardRecord::default()
        })),
        Just(Some(RewardRecord {
            creatures: vec![ArmyStack {
                slot: 0,
                creature: IMP,
                count: 3,
            }],
            ..RewardRecord::default()
        })),
    ]
}

/// The game of [`setup`] with a Seer's Hut at [`AT`] (object 0) and a Quest Guard at [`GUARD`]
/// (object 1) holding these quests.
fn quests_game(rules: &GameRuleset, hut: QuestSetup, guard: QuestSetup) -> GameState {
    let mut setup = setup();
    setup.map.objects = vec![
        reward_at(rules, "t:seer", Holds::Quest(Box::new(hut))),
        ObjectSetup {
            anchor: GUARD,
            ..reward_at(rules, "t:quest_guard", Holds::Quest(Box::new(guard)))
        },
    ];
    GameState::new(rules, &setup, 7).unwrap()
}

/// The tile one step from `from` in direction `d` (0 to 7), if on the 4 × 4 map.
fn step(from: Pos, d: u8) -> Option<Pos> {
    let (dx, dy) = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ][usize::from(d)];
    let x = u16::try_from(i32::from(from.x) + dx)
        .ok()
        .filter(|&x| x < 4)?;
    let y = u16::try_from(i32::from(from.y) + dy)
        .ok()
        .filter(|&y| y < 4)?;
    Some(Pos::new(x, y, 0))
}

/// The quest objects' completions and removals among `events`: (anchor, hero, viewers).
fn completions(events: &[GameEvent]) -> (Vec<(Pos, HeroId, Viewers)>, Vec<Pos>) {
    let (mut done, mut gone) = (Vec::new(), Vec::new());
    for event in events {
        if let GameEvent::Adventure(AdventureEvent { kind, seen_by }) = event {
            match kind {
                AdventureEventKind::QuestCompleted { hero, anchor, .. } => {
                    done.push((*anchor, *hero, *seen_by));
                }
                AdventureEventKind::ObjectRemoved { anchor, .. } => gone.push(*anchor),
                _ => {}
            }
        }
    }
    (done, gone)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// E12's increment 2 (design note §34, criterion 6; the audit, T20): random visits of a Seer's
    /// Hut and a Quest Guard by two players' heroes over a few days, with random missions, a
    /// random reward and deadlines, their questions accepted or declined. A quest is completed at
    /// most once, by an accepted question of the player whose hero met it, told to that player
    /// alone, its price paid once with it (ADV-QST-003, -004) and its held flag never back; the
    /// guard leaves the map once, with its completion (ADV-QST-007). Every other command takes
    /// nothing: a visit that completes nothing (no quest, the deadline passed, a failing check, a
    /// question opened) and a declined question leave the quests' flags, the heroes, their armies
    /// and the treasuries as they were, but the visitor's own visited bit (ADV-QST-004, -006). No
    /// command empties an army (A-68, `ADV-QUIRK-77`). The driver never steps onto the other
    /// hero (no battle); a rejected command changes nothing (`play`).
    // covers: ADV-QST-003, ADV-QST-004, ADV-QST-006, ADV-QST-007
    #[test]
    fn random_visits_complete_each_quest_once_and_take_nothing_else(
        missions in (mission(), mission()),
        reward in reward(),
        deadlines in (proptest::option::of(1u32..4), proptest::option::of(1u32..4)),
        steps in proptest::collection::vec(0u8..14, 0..120),
    ) {
        let rules = rules();
        let price = |mission: &Mission| match mission {
            Mission::Resources(amounts) => amounts[0].1,
            _ => 0,
        };
        let prices = [price(&missions.0), price(&missions.1)];
        let reward_gold = reward
            .as_ref()
            .and_then(|r| r.resources.first())
            .map_or(0, |&(_, gold)| gold);
        let hut = QuestSetup { mission: missions.0, deadline: deadlines.0, reward };
        let guard = QuestSetup { mission: missions.1, deadline: deadlines.1, reward: None };
        let mut state = quests_game(&rules, hut, guard);
        let anchors = [AT, GUARD];
        let mut completed = [0u8; 2];
        for kind in steps {
            let Some(player) = [RED, BLUE].into_iter().find(|&p| state.is_acting(p)) else {
                break;
            };
            let Some(hero) = state.adventure().heroes().iter().find(|h| h.owner == player) else {
                break;
            };
            let (id, pos) = (hero.id, hero.pos);
            let command = match kind {
                0..=7 => match step(pos, kind) {
                    // Never onto the other hero: no battle in this property.
                    Some(to) if state.adventure().heroes().iter().all(|h| h.pos != to) => {
                        let path = vec![to];
                        GameCommand::Adventure(AdventureCommand::MoveHero { hero: id, path })
                    }
                    _ => continue,
                },
                8 => GameCommand::Adventure(AdventureCommand::Revisit { hero: id }),
                9 | 10 => ACCEPT,
                11 => DECLINE,
                12 => CLOSE,
                _ => GameCommand::EndTurn,
            };
            let before = state.clone();
            let Ok(events) = play(&mut state, &rules, player, command.clone()) else {
                continue;
            };
            let (done, gone) = completions(&events);
            let paid: u32 = events
                .iter()
                .map(|e| match e {
                    GameEvent::ResourcePaid { player: p, resource, amount } => {
                        prop_assert_eq!((*p, *resource), (player, GOLD));
                        Ok(*amount)
                    }
                    _ => Ok(0),
                })
                .sum::<Result<u32, TestCaseError>>()?;
            let mut expected_paid = 0;
            for (index, anchor) in anchors.into_iter().enumerate() {
                let (was, now) = (
                    before.adventure().quest(index).unwrap(),
                    state.adventure().quest(index).unwrap(),
                );
                let here: Vec<_> = done.iter().filter(|(at, ..)| *at == anchor).collect();
                prop_assert!(here.len() <= 1, "{:?}", events);
                prop_assert_eq!(was.held && !now.held, !here.is_empty(), "{:?}", events);
                prop_assert!(!now.held || was.held, "a quest held again");
                // Only the actor's own bit may be set, and no bit is cleared.
                prop_assert_eq!(now.visited & was.visited, was.visited);
                prop_assert_eq!((now.visited ^ was.visited) & !(1u8 << player.raw()), 0);
                if let Some((_, by, seen_by)) = here.first() {
                    completed[index] += 1;
                    prop_assert_eq!(&command, &ACCEPT);
                    prop_assert_eq!(*seen_by, Viewers::NONE.with(player));
                    prop_assert_eq!(state.adventure().hero(*by).map(|h| h.owner), Some(player));
                    expected_paid += prices[index];
                }
                prop_assert!(completed[index] <= 1);
            }
            // The guard leaves the map with its completion alone, once.
            prop_assert_eq!(gone.contains(&GUARD), done.iter().any(|(at, ..)| *at == GUARD));
            prop_assert_eq!(state.adventure().is_removed(1), completed[1] == 1);
            prop_assert_eq!(paid, expected_paid);
            // A-68: no army emptied.
            for on_map in state.adventure().heroes() {
                prop_assert!(on_map.army.iter().any(|s| s.count > 0), "{:?}", on_map);
            }
            if command == GameCommand::EndTurn {
                continue;
            }
            // The treasuries: only a completion's price and a hut's gold move the actor's.
            let hut_done = done.iter().any(|(at, ..)| *at == AT);
            for p in [RED, BLUE] {
                let gold = |state: &GameState| i64::from(state.treasury(p).unwrap()[0]);
                let gained = if p == player && hut_done { reward_gold } else { 0 };
                let spent = if p == player { paid } else { 0 };
                let expected = gold(&before) - i64::from(spent) + i64::from(gained);
                prop_assert_eq!(gold(&state), expected);
            }
            if done.is_empty() && command != CLOSE {
                // Nothing taken: the heroes and their armies as they were.
                prop_assert_eq!(state.heroes(), before.heroes());
                let heroes = |state: &GameState| -> Vec<_> {
                    state.adventure().heroes().iter().map(|h| h.army.clone()).collect()
                };
                prop_assert_eq!(heroes(&state), heroes(&before));
            }
        }
    }
}

// covers: ADV-QST-004, HER-EXP-001
#[test]
fn a_quest_s_question_tells_what_its_experience_gives_the_visiting_hero() {
    let rules = rules();
    let reward = |experience| RewardRecord {
        hero: HeroReward {
            experience,
            ..HeroReward::default()
        },
        ..RewardRecord::default()
    };
    // No gold asked: the question at once, its picture's number with the hero's Learning.
    let mut state = quest_at(&rules, "t:seer", 1, Some(reward(1000)));
    play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
    let told = match decision(&state, &rules, RED) {
        Some(DecisionView::Offer { experience, .. }) => experience,
        other => unreachable!("{other:?}"),
    };
    let details = state.hero(HERO).unwrap();
    assert_eq!(
        told,
        h3_heroes::gained_experience(details, rules.core(), 1000)
    );
    assert!(told >= 1000);
}
