//! Tests of what the game applies of increment 7's pickups, teachers and finds (E08 T62a; ADR-0017
//! point 10): a visit's hero changes and experience with its level-ups, the gift's price and the
//! find's question as offers, the choices and the University as decisions with their typed
//! answers (T63a), a won guarded artifact and a beaten monster's artifact.

use h3_adventure::{
    AdventureEvent, AdventureEventKind, Guards, Holds, Known, KnownPart, MonsterSetup, ObjectSetup,
    Offer, OfferKind, TileMask, UniversityPlace, Viewers,
};
use h3_contracts::{Army, BattleOutcome, BattleResult, BattleSide, HeroOutcome};
use h3_heroes::SlotState;
use h3_heroes::{ArtifactInstance, HeroChange};

use super::decisions::{ACCEPT, BLUE, DECLINE, GOLD, RED, after_steps, move_hero, play};
use super::mines::fight;
use super::*;

pub(super) const HERO: HeroId = HeroId::new(0);
/// The tile the objects stand on, beside red's hero at (0, 0).
pub(super) const AT: Pos = Pos::new(1, 0, 0);
const RING: ArtifactTypeId = ArtifactTypeId::from_raw(4);

/// An object of type `k` at [`AT`], holding `holds`.
pub(super) fn reward_at(rules: &GameRuleset, k: &str, holds: Holds) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: AT,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key(k),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds,
        owner: None,
    }
}

/// [`setup`] (2 000 gold each) with this object.
pub(super) fn game(rules: &GameRuleset, object: ObjectSetup) -> GameState {
    let mut setup = setup();
    setup.map.objects = vec![object];
    GameState::new(rules, &setup, 7).unwrap()
}

/// Red's hero visits the object at [`AT`]: the events after its step.
pub(super) fn visit(state: &mut GameState, rules: &GameRuleset) -> Vec<GameEvent> {
    after_steps(play(state, rules, RED, move_hero(0, &[AT])).unwrap())
}

/// The change told to red of its hero.
pub(super) fn changed(change: HeroChange) -> GameEvent {
    GameEvent::HeroChanged {
        player: RED,
        hero: HERO,
        change,
    }
}

/// Red's hero's once-per-hero mark of the object at [`AT`], of the type `k`, told after the command
/// (E24 L5).
fn marked(rules: &GameRuleset, k: &str) -> GameEvent {
    GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::HeroMarked {
            hero: HERO,
            object_type: rules.adventure().object_type_by_key(k).unwrap(),
            anchor: AT,
        },
        seen_by: Viewers::NONE.with(RED),
    })
}

/// What red knows of the object at [`AT`], of the type `k`, told after the command (E24 L5).
fn known_told(rules: &GameRuleset, k: &str, part: KnownPart) -> GameEvent {
    GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::ObjectKnown {
            object_type: rules.adventure().object_type_by_key(k).unwrap(),
            anchor: AT,
            part,
        },
        seen_by: Viewers::NONE.with(RED),
    })
}

/// Red's gold.
pub(super) fn gold(state: &GameState) -> u32 {
    state.treasury(RED).unwrap()[0]
}

// covers: ADV-TCH-001, GAM-DEC-002
#[test]
fn a_gifts_experience_reaches_the_hero_with_its_level() {
    let rules = rules();
    let mut state = game(&rules, reward_at(&rules, "t:stone", Holds::Nothing));
    let before = state.hero(HERO).unwrap().experience;
    let events = visit(&mut state, &rules);
    assert_eq!(events[0], changed(HeroChange::GainExperience(1000)));
    let hero = state.hero(HERO).unwrap();
    assert_eq!(hero.experience, before + 1000);
    assert!(
        hero.level == 2 || state.waiting_for() == Some(RED),
        "the level it brings is given"
    );
    assert!(state.adventure().is_marked(HERO, 0));
}

/// The answer command of `answer`.
pub(super) const fn answered(answer: Answer) -> GameCommand {
    GameCommand::Answer(answer)
}

/// Every answer of another kind than `kind`'s, each rejected as `WrongAnswer` by a decision of
/// that kind (E08 T63a), with the state unchanged ([`play`] checks it).
fn wrong_kinds(state: &mut GameState, rules: &GameRuleset, right: &[Answer]) {
    let all = [
        Answer::Offer(Consent::Accept),
        Answer::Offer(Consent::Decline),
        Answer::LevelUp(SkillOffer::First),
        Answer::Chest(ChestChoice::Gold),
        Answer::Arena(ArenaChoice::Attack),
        Answer::School(SchoolChoice::Leave),
        Answer::University(UniversityAnswer::Leave),
        Answer::Close,
    ];
    for answer in all.into_iter().filter(|a| !right.contains(a)) {
        let refused = play(state, rules, RED, answered(answer));
        assert_eq!(refused, Err(GameCommandError::WrongAnswer), "{answer:?}");
    }
}

/// The open decision's view as red sees it.
fn seen(state: &GameState, rules: &GameRuleset) -> Option<DecisionView> {
    observe(state, rules, Viewer::Player(RED)).decision
}

// covers: ADV-PIK-005, GAM-DEC-005
#[test]
fn a_chests_choice_opens_as_a_decision_and_gives_its_gold_or_experience() {
    let rules = rules();
    let chest = rules.adventure().object_type_by_key("t:chest").unwrap();
    let mut state = game(&rules, reward_at(&rules, "t:chest", Holds::Nothing));
    let opened = GameEvent::ChoiceOpened {
        player: RED,
        hero: HERO,
        object_type: chest,
        anchor: AT,
    };
    // The chest leaves the map with the visit; the choice is red's alone, shown with both amounts.
    assert_eq!(visit(&mut state, &rules).last(), Some(&opened));
    assert!(state.adventure().is_removed(0));
    let choice = state.choice(RED).unwrap().clone();
    let ChoiceKind::Chest {
        gold: amount,
        experience,
    } = choice.kind
    else {
        panic!("{choice:?}")
    };
    assert_eq!((amount, experience), ((GOLD, 1500), 1000));
    assert_eq!(seen(&state, &rules), Some(DecisionView::Choice(choice)));
    assert_eq!(observe(&state, &rules, Viewer::Player(BLUE)).decision, None);
    assert_eq!(project(&opened, Viewer::Player(BLUE)), None);
    let gold_answer = Answer::Chest(ChestChoice::Gold);
    let experience_answer = Answer::Chest(ChestChoice::Experience);
    assert_eq!(
        legal_commands(&state, &rules, Actor::Player(RED)),
        [answered(gold_answer), answered(experience_answer)]
    );
    assert_eq!(default_answer(&state, &rules, RED), Some(gold_answer));
    wrong_kinds(&mut state, &rules, &[gold_answer, experience_answer]);
    let refused = play(&mut state, &rules, RED, GameCommand::EndTurn);
    assert_eq!(refused, Err(GameCommandError::DecisionOpen));
    // Hashed with the decision.
    let mut experience = state.clone();
    let mut fresh = game(&rules, reward_at(&rules, "t:chest", Holds::Nothing));
    assert_ne!(state.state_hash(), fresh.state_hash());
    let events = play(&mut state, &rules, RED, answered(gold_answer)).unwrap();
    let closed = GameEvent::DecisionClosed { player: RED };
    let gained = GameEvent::ResourceGained {
        player: RED,
        resource: GOLD,
        amount: 1500,
    };
    assert_eq!(events, [closed, gained]);
    assert_eq!((gold(&state), state.choice(RED)), (3500, None));
    let events = play(&mut experience, &rules, RED, answered(experience_answer)).unwrap();
    assert_eq!(
        events[..2],
        [closed, changed(HeroChange::GainExperience(1000))]
    );
    assert_eq!(gold(&experience), 2000);
    // The other answer is no longer legal.
    let refused = play(&mut fresh, &rules, RED, answered(gold_answer));
    assert_eq!(refused, Err(GameCommandError::NoDecision));
}

// covers: ADV-TCH-001, GAM-DEC-005
#[test]
fn the_arena_is_answered_with_one_of_its_skills_and_cannot_be_left() {
    let rules = rules();
    let mut state = game(&rules, reward_at(&rules, "t:arena", Holds::Nothing));
    visit(&mut state, &rules);
    let (attack, defense) = (
        Answer::Arena(ArenaChoice::Attack),
        Answer::Arena(ArenaChoice::Defense),
    );
    assert_eq!(
        legal_commands(&state, &rules, Actor::Player(RED)),
        [answered(attack), answered(defense)]
    );
    assert_eq!(default_answer(&state, &rules, RED), Some(attack));
    wrong_kinds(&mut state, &rules, &[attack, defense]);
    // Hashed with the decision.
    let fresh = game(&rules, reward_at(&rules, "t:arena", Holds::Nothing));
    assert_ne!(state.state_hash(), fresh.state_hash());
    let mut first = state.clone();
    let before = state.hero(HERO).unwrap().primary;
    let events = play(&mut state, &rules, RED, answered(defense)).unwrap();
    let closed = GameEvent::DecisionClosed { player: RED };
    assert_eq!(
        events,
        [
            closed,
            changed(HeroChange::GainPrimary([0, 2, 0, 0])),
            marked(&rules, "t:arena")
        ]
    );
    assert_eq!(state.hero(HERO).unwrap().primary[1], before[1] + 2);
    assert!(state.adventure().is_marked(HERO, 0));
    let events = play(&mut first, &rules, RED, answered(attack)).unwrap();
    assert_eq!(
        events,
        [
            closed,
            changed(HeroChange::GainPrimary([2, 0, 0, 0])),
            marked(&rules, "t:arena")
        ]
    );
    // Marked: a second visit opens nothing, told why (E24 L5).
    let nothing = GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::NothingGained {
            hero: HERO,
            object_type: rules.adventure().object_type_by_key("t:arena").unwrap(),
            anchor: AT,
            why: h3_adventure::NothingWhy::Visited,
        },
        seen_by: Viewers::NONE.with(RED),
    });
    assert_eq!(visit(&mut state, &rules), [nothing]);
}

// covers: ADV-TCH-002, GAM-DEC-005
#[test]
fn a_school_opens_when_its_price_is_paid_and_may_be_left() {
    let rules = rules();
    let school = rules.adventure().object_type_by_key("t:school").unwrap();
    let mut state = game(&rules, reward_at(&rules, "t:school", Holds::Nothing));
    visit(&mut state, &rules);
    let answers = [
        SchoolChoice::First,
        SchoolChoice::Second,
        SchoolChoice::Leave,
    ]
    .map(Answer::School);
    assert_eq!(
        legal_commands(&state, &rules, Actor::Player(RED)),
        answers.map(answered)
    );
    assert_eq!(default_answer(&state, &rules, RED), Some(answers[2]));
    wrong_kinds(&mut state, &rules, &answers);
    let Some(DecisionView::Choice(choice)) = seen(&state, &rules) else {
        panic!("no choice")
    };
    assert_eq!(choice.price(), [(GOLD, 1000)]);
    // Hashed with the decision.
    let fresh = game(&rules, reward_at(&rules, "t:school", Holds::Nothing));
    assert_ne!(state.state_hash(), fresh.state_hash());
    // Left: nothing paid, no mark, nothing given.
    let mut taken = state.clone();
    let mut first = state.clone();
    let closed = GameEvent::DecisionClosed { player: RED };
    let events = play(&mut state, &rules, RED, answered(answers[2])).unwrap();
    assert_eq!(events, [closed]);
    assert_eq!(gold(&state), 2000);
    assert!(!state.adventure().is_marked(HERO, 0));
    // Taken: the price, then the skill and the mark.
    let events = play(&mut taken, &rules, RED, answered(answers[1])).unwrap();
    let paid = GameEvent::ResourcePaid {
        player: RED,
        resource: GOLD,
        amount: 1000,
    };
    assert_eq!(
        events,
        [
            closed,
            paid,
            changed(HeroChange::GainPrimary([0, 0, 0, 1])),
            marked(&rules, "t:school")
        ]
    );
    assert_eq!(gold(&taken), 1000);
    assert!(taken.adventure().is_marked(HERO, 0));
    let events = play(&mut first, &rules, RED, answered(answers[0])).unwrap();
    assert_eq!(events[2], changed(HeroChange::GainPrimary([0, 0, 1, 0])));
    // A treasury that cannot pay: refused, told to the player, no decision.
    let mut poor = game(&rules, reward_at(&rules, "t:school", Holds::Nothing));
    poor.set_resource(RED, GOLD, 999);
    let events = visit(&mut poor, &rules);
    let refused = GameEvent::OfferRefused {
        player: RED,
        hero: HERO,
        object_type: school,
        anchor: AT,
    };
    assert_eq!(events, [refused]);
    assert!(!poor.has_decision(RED));
}

// covers: ADV-TCH-007, GAM-DEC-006, HER-CHG-004
#[test]
fn a_university_sells_its_open_slots_until_it_is_left() {
    let rules = rules();
    let university = rules
        .adventure()
        .object_type_by_key("t:university")
        .unwrap();
    let mut state = game(&rules, reward_at(&rules, "t:university", Holds::Nothing));
    state.set_resource(RED, GOLD, 4000);
    let opened = GameEvent::UniversityOpened {
        player: RED,
        hero: HERO,
        place: UniversityPlace::Object {
            object_type: university,
            anchor: AT,
        },
    };
    // The skills it offers, which red's observation keeps, told its visitor alone after the
    // command (E24 L5).
    let events = visit(&mut state, &rules);
    let known = observe(&state, &rules, Viewer::Player(RED)).adventure.known;
    let Known::Skills(offered) = &known[0].known else {
        panic!("{known:?}")
    };
    let offered = offered.iter().map(|&skill| {
        let part = KnownPart::Offered(skill);
        known_told(&rules, "t:university", part)
    });
    let told: Vec<GameEvent> = [opened].into_iter().chain(offered).collect();
    assert!(told.len() > 1);
    assert_eq!(events, told);
    assert_eq!(project(&opened, Viewer::Player(BLUE)), None);
    let visit_of = state.university(RED).unwrap().clone();
    assert_eq!(visit_of.price, [(GOLD, 2000)]);
    let Some(DecisionView::University { visit, slots }) = seen(&state, &rules) else {
        panic!("no University")
    };
    assert_eq!(visit, visit_of);
    let open: Vec<u8> = (0..)
        .zip(&slots)
        .filter(|&(_, &slot)| slot == SlotState::Open)
        .map(|(i, _)| i)
        .collect();
    assert!(!open.is_empty(), "{slots:?}");
    let buy = |slot| Answer::University(UniversityAnswer::Buy(slot));
    let leave = Answer::University(UniversityAnswer::Leave);
    let listed: Vec<GameCommand> = open
        .iter()
        .map(|&slot| answered(buy(slot)))
        .chain([answered(leave)])
        .collect();
    assert_eq!(legal_commands(&state, &rules, Actor::Player(RED)), listed);
    assert_eq!(default_answer(&state, &rules, RED), Some(leave));
    wrong_kinds(&mut state, &rules, &[leave]);
    // Hashed with the decision.
    let mut fresh = game(&rules, reward_at(&rules, "t:university", Holds::Nothing));
    fresh.set_resource(RED, GOLD, 4000);
    assert_ne!(state.state_hash(), fresh.state_hash());
    // A slot it lacks is closed.
    let refused = play(&mut state, &rules, RED, answered(buy(9)));
    assert_eq!(refused, Err(GameCommandError::SlotClosed));
    // A treasury that cannot pay: no purchase listed, and one is refused.
    let slot = open[0];
    let mut poor = state.clone();
    poor.set_resource(RED, GOLD, 1999);
    assert_eq!(
        legal_commands(&poor, &rules, Actor::Player(RED)),
        [answered(leave)]
    );
    let refused = play(&mut poor, &rules, RED, answered(buy(slot)));
    assert_eq!(refused, Err(GameCommandError::CannotPay));
    // A purchase: the price, then the skill at Basic; the University stays open.
    let skill = visit.skills[usize::from(slot)];
    let events = play(&mut state, &rules, RED, answered(buy(slot))).unwrap();
    let paid = GameEvent::ResourcePaid {
        player: RED,
        resource: GOLD,
        amount: 2000,
    };
    let learned = changed(HeroChange::RaiseSkill { skill, level: 1 });
    assert_eq!(events, [paid, learned]);
    assert_eq!(gold(&state), 2000);
    assert!(state.university(RED).is_some());
    // The bought slot is known now: closed.
    let Some(DecisionView::University { slots, .. }) = seen(&state, &rules) else {
        panic!("no University")
    };
    assert_eq!(slots[usize::from(slot)], SlotState::Known);
    let refused = play(&mut state, &rules, RED, answered(buy(slot)));
    assert_eq!(refused, Err(GameCommandError::SlotClosed));
    // Left: closed, told to red.
    let events = play(&mut state, &rules, RED, answered(leave)).unwrap();
    assert_eq!(events, [GameEvent::DecisionClosed { player: RED }]);
    assert!(!state.has_decision(RED));
}

// covers: ADV-TCH-003, GAM-DEC-001
#[test]
fn a_gifts_price_opens_as_an_offer_when_the_treasury_can_pay() {
    let rules = rules();
    let tree = rules.adventure().object_type_by_key("t:tree").unwrap();
    let mut state = game(&rules, reward_at(&rules, "t:tree", Holds::Nothing));
    visit(&mut state, &rules);
    let offer = state.decision(RED).unwrap().clone();
    assert_eq!(
        (offer.object_type, offer.kind.clone()),
        (
            tree,
            OfferKind::Gift {
                price: vec![(GOLD, 1000)]
            }
        )
    );
    // The open offer is hashed with its kind and price.
    let mut declined = state.clone();
    play(&mut declined, &rules, RED, DECLINE).unwrap();
    assert_ne!(state.state_hash(), declined.state_hash());
    assert!(!declined.adventure().is_marked(HERO, 0));
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    assert!(events.contains(&GameEvent::ResourcePaid {
        player: RED,
        resource: GOLD,
        amount: 1000,
    }));
    assert!(events.contains(&changed(HeroChange::GainExperience(1000))));
    assert_eq!(gold(&state), 1000);
    assert!(state.adventure().is_marked(HERO, 0));
    // A price the treasury cannot pay: refused, told to the player.
    let dear = rules.adventure().object_type_by_key("t:dear_tree").unwrap();
    let mut state = game(&rules, reward_at(&rules, "t:dear_tree", Holds::Nothing));
    assert_eq!(
        visit(&mut state, &rules),
        [GameEvent::OfferRefused {
            player: RED,
            hero: HERO,
            object_type: dear,
            anchor: AT,
        }]
    );
}

/// Red's hero's battle bonuses on the map.
pub(super) fn bonuses_of(state: &GameState) -> h3_adventure::HeroBonuses {
    state.adventure().visit_marks(HERO).bonuses().clone()
}

/// The once-mark told to red of its hero, gained (`held`) or dropped (E08 T115a).
pub(super) fn once_told(mark: u8, morale: i8, luck: i8, held: bool) -> GameEvent {
    GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::OnceMarkChanged {
            hero: HERO,
            bonus: h3_heroes::VisitBonus { mark, morale, luck },
            held,
        },
        seen_by: Viewers::NONE.with(RED),
    })
}

// covers: ADV-PIK-011, HER-ADV-008, GAM-BAT-014
#[test]
fn the_tombs_question_opens_and_its_morale_stays_on_the_hero_until_its_battle() {
    let rules = rules();
    let mut state = game(&rules, reward_at(&rules, "t:tomb", Holds::Nothing));
    visit(&mut state, &rules);
    assert_eq!(state.decision(RED).unwrap().kind, OfferKind::Search);
    let mut declined = state.clone();
    play(&mut declined, &rules, RED, DECLINE).unwrap();
    assert_ne!(state.state_hash(), declined.state_hash());
    assert!(bonuses_of(&declined).is_empty());
    // E08 T115a: the hero on the map's, under the Tomb's mark 0, told to its owner after the
    // visit's events; last, since E24 L5, that the Tomb is empty.
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    let last = [
        once_told(0, -3, 0, true),
        known_told(&rules, "t:tomb", KnownPart::Emptied(true)),
    ];
    assert_eq!(events[events.len() - 2..], last);
    let tomb = bonuses_of(&state);
    assert_eq!((tomb.morale, tomb.luck, tomb.has_mark(0)), (0, 0, true));
    assert_eq!(tomb.once[0].morale, -3);
    assert!(state.adventure().is_emptied(0) && state.adventure().knows(RED, 0));
    // Its battle hero has it as the visit's source (ADR-0013 point 15.1 amended, CLT-Q40).
    let effects = state.battle_hero(&rules, HERO).unwrap().effects;
    assert!(effects.contains(&h3_contracts::BattleEffect::Morale {
        amount: -3,
        affects: h3_content::Affects::Own,
        source: h3_contracts::EffectSource::Visit { mark: 0 },
    }));
    // Its battle's end clears it (GAM-BAT-014).
    let sides = ([Some(RED), None], [Some(HERO), None], AT);
    state.end_battle(&rules, sides, None, &won(), &mut Vec::new());
    assert!(bonuses_of(&state).is_empty());
}

/// Red's victory over a side without a hero at [`AT`], keeping its nine imps.
pub(super) fn won() -> BattleOutcome {
    BattleOutcome {
        result: BattleResult::Victory(BattleSide::Attacker),
        survivors: [
            Army {
                stacks: vec![ArmyStack {
                    slot: 1,
                    creature: IMP,
                    count: 9,
                }],
            },
            Army { stacks: vec![] },
        ],
        war_machines: [vec![], vec![]],
        stacks: [vec![], vec![]],
        surrender_cost: None,
        heroes: [
            Some(HeroOutcome {
                mana: 0,
                learned: vec![],
            }),
            None,
        ],
        rounds: 1,
    }
}

// covers: ADV-PIK-007, ADV-MON-011
#[test]
fn a_won_guarded_artifact_and_a_beaten_monsters_artifact_reach_the_hero() {
    let rules = rules();
    let guards = Guards {
        army: vec![ArmyStack {
            slot: 0,
            creature: IMP,
            count: 2,
        }],
        question: true,
    };
    let guarded = ObjectSetup {
        guards: Some(guards),
        ..reward_at(&rules, "t:artifact", Holds::Artifact(RING.into()))
    };
    let monster = ObjectSetup {
        monster: Some(MonsterSetup {
            creature: Some(IMP),
            count: 2,
            disposition: 0,
            never_flees: true,
            no_growth: false,
            treasure: vec![(GOLD, 100)],
            artifact: Some(RING),
        }),
        ..reward_at(&rules, "t:monster", Holds::Nothing)
    };
    // E24 M8 T3b (MCL-Q84 (a)): the artifact's question names its guards' first stack, as the
    // visitor sees it (the word of its count, never the count).
    let mut asked = game(&rules, guarded.clone());
    visit(&mut asked, &rules);
    let seen = observe(&asked, &rules, Viewer::Player(RED)).decision;
    let words = rules.adventure().params().monsters().unwrap();
    assert!(matches!(
        seen,
        Some(DecisionView::Offer {
            offer: Offer {
                kind: OfferKind::Fight,
                ..
            },
            guards: Some(GuardsSeen { creature, count_word }),
            asking: None,
            experience: 0,
        }) if creature == IMP && count_word == words.count_word(2)
    ));
    // E31 T6e4b1 (row 27): red's world keeps the stack its question names, at the middle count of
    // its word, and shows the same question.
    world::holds(&asked, &rules);
    let world = asked.world(&rules, RED, world::WORLD_SEED);
    let middle = words.count_middle(words.count_word(2));
    assert_eq!(
        world.adventure().guards_left(0),
        [ArmyStack {
            slot: 0,
            creature: IMP,
            count: middle,
        }]
    );
    let sides = ([Some(RED), None], [Some(HERO), None], AT);
    for (object, gained) in [(guarded, 0), (monster, 100)] {
        let mut state = game(&rules, object);
        let mut events = Vec::new();
        state.end_battle(&rules, sides, None, &won(), &mut events);
        state.run_rests(&rules, &mut events);
        let ring = ArtifactInstance::from(RING);
        assert!(events.contains(&changed(HeroChange::AddArtifact(ring))));
        assert!(state.hero(HERO).unwrap().worn.contains(&Some(ring)));
        assert_eq!(gold(&state), 2000 + gained);
        assert!(state.adventure().is_removed(0));
    }
}

/// A savage wandering monster of two imps at (2, 0), which guards [`AT`] (ADV-MON-005) and always
/// fights.
pub(super) fn guard(rules: &GameRuleset) -> ObjectSetup {
    ObjectSetup {
        anchor: Pos::new(2, 0, 0),
        monster: Some(MonsterSetup {
            creature: Some(IMP),
            count: 2,
            disposition: 4,
            never_flees: true,
            no_growth: false,
            treasure: vec![],
            artifact: None,
        }),
        ..reward_at(rules, "t:monster", Holds::Nothing)
    }
}

/// Whether `events` start a battle.
pub(super) fn starts_battle(events: &[GameEvent]) -> bool {
    events
        .iter()
        .any(|e| matches!(e, GameEvent::BattleStarted { .. }))
}

/// Plays red's battle to its end ([`fight`]) and answers the level-ups it gave with
/// their first skill: every event.
pub(super) fn win(state: &mut GameState, rules: &GameRuleset) -> Vec<GameEvent> {
    let mut events = fight(state, rules);
    while state.level_up(RED).is_some() {
        let first = answered(Answer::LevelUp(SkillOffer::First));
        events.extend(play(state, rules, RED, first).unwrap());
    }
    events
}

/// Red's side retreats from its battle at its first turn to act (the system playing the other
/// side): every event.
fn retreat(state: &mut GameState, rules: &GameRuleset) -> Vec<GameEvent> {
    let mut all = Vec::new();
    while let Some(battle) = state.battle(RED) {
        let actor = battle.owner_to_act().map_or(Actor::System, Actor::Player);
        let listed = legal_commands(state, rules, actor);
        let leaves = |c: &&GameCommand| matches!(c, GameCommand::Battle(c) if c.leaves_battle());
        let command = match actor {
            Actor::Player(_) => listed.iter().find(leaves),
            _ => listed.iter().rfind(|c| !leaves(c)),
        };
        apply(state, rules, actor, command.unwrap().clone(), &mut all).unwrap();
    }
    all
}

// covers: ADV-MON-006, GAM-DEC-005, GAM-DEC-006, GAM-DEC-007
#[test]
fn a_guard_fights_first_and_the_tiles_choice_university_or_gift_follows_its_win() {
    let rules = rules();
    let with_guard = |k: &str| {
        let mut setup = setup();
        setup.map.objects = vec![reward_at(&rules, k, Holds::Nothing), guard(&rules)];
        GameState::new(&rules, &setup, 7).unwrap()
    };
    let opens = |events: &[GameEvent]| {
        events.iter().any(|e| {
            matches!(
                e,
                GameEvent::ChoiceOpened { .. } | GameEvent::UniversityOpened { .. }
            )
        })
    };
    // The guard's battle at once, the tile's visit held (E08 T103d, decision 279); its choice or
    // University once the battle is won and its levels given (before it the guard waited for
    // the choice's answer or the University's leaving, E08 T63b to T103d).
    for k in ["t:in_arena", "t:in_school", "t:in_university"] {
        let mut state = with_guard(k);
        let events = visit(&mut state, &rules);
        assert!(starts_battle(&events) && !opens(&events), "{k}: {events:?}");
        assert_eq!(state.held_rests(), 1);
        let events = win(&mut state, &rules);
        assert!(opens(&events), "{k}: {events:?}");
        assert_eq!(state.held_rests(), 0);
    }
    // A gift without a decision: the battle reads the hero as it stepped, the stone's experience
    // and its level after the win (batch E11c's E11-22: experience 0 at the battle's opening).
    let mut state = with_guard("t:in_stone");
    let primary = state.hero(HERO).unwrap().primary;
    let events = visit(&mut state, &rules);
    assert!(starts_battle(&events), "{events:?}");
    assert!(!events.contains(&changed(HeroChange::GainExperience(1000))));
    let fought = state
        .battle(RED)
        .unwrap()
        .state()
        .hero(BattleSide::Attacker);
    let fought = fought.map(|h| [h.attack, h.defense, h.power, h.knowledge]);
    assert_eq!(fought, Some(primary));
    let events = fight(&mut state, &rules);
    let ended = events
        .iter()
        .position(|e| matches!(e, GameEvent::BattleEnded { .. }));
    let gained = events
        .iter()
        .position(|e| *e == changed(HeroChange::GainExperience(1000)));
    assert!(ended.unwrap() < gained.unwrap(), "{events:?}");
    assert!(state.level_up(RED).is_some());
    // A hero the battle takes off the map visits nothing: the held visit runs and gives nothing.
    let mut state = with_guard("t:in_stone");
    visit(&mut state, &rules);
    let events = retreat(&mut state, &rules);
    assert!(state.adventure().hero(HERO).is_none(), "{events:?}");
    assert!(!events.contains(&changed(HeroChange::GainExperience(1000))));
    assert_eq!(state.held_rests(), 0);
}
