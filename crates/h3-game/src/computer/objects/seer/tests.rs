//! The Seer's Hut's value, its reward's value and the computer's answer at the hut (E12 T18b) on
//! the object values' fixture: red's hero with an experience weight of 0.5 (one level 500), gains
//! of 100 (Spell Power) and 200 (Knowledge), the weights 0.1 (gold) and 1.0 to 1.4.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Holds, Mission, Offer, OfferKind, Pos, QuestSetup, RewardRecord};
use h3_content::{ArtifactTypeId, CreatureTypeId, ResourceId, SkillId, SpellId};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_heroes::{ArtifactInstance, HeroReward};

use super::super::Class;
use super::super::tests::{Case, RING, game, object, play, rules, walk};
use super::*;
use crate::computer::answer::offered;
use crate::{Answer, Consent, GameCommand, GameRuleset, GameState};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const GOLD: ResourceId = ResourceId::from_raw(0);
const GEMS: ResourceId = ResourceId::from_raw(5);

/// The tile beside red's hero the hut stands on.
const AT: Pos = Pos::new(1, 0, 0);

/// A reward of the hero's half `hero` alone.
fn hero(hero: HeroReward) -> RewardRecord {
    RewardRecord {
        hero,
        ..RewardRecord::default()
    }
}

/// A reward of `experience`.
fn experience(experience: u32) -> RewardRecord {
    hero(HeroReward {
        experience,
        ..HeroReward::default()
    })
}

/// A reward of `amount` of `resource`.
fn resource(resource: ResourceId, amount: i32) -> RewardRecord {
    RewardRecord {
        resources: vec![(resource, amount)],
        ..RewardRecord::default()
    }
}

/// The value of `reward` to `case`'s hero.
fn valued(case: &Case<'_>, reward: Option<RewardRecord>) -> i32 {
    case.ask(|a| super::reward(a.asked, reward.as_ref()))
}

/// A quest of `mission` with no deadline and `reward`.
fn quest(mission: Mission, reward: Option<RewardRecord>) -> QuestSetup {
    QuestSetup {
        mission,
        deadline: None,
        reward,
    }
}

/// The game with a Seer's Hut beside red's hero holding `quest`, or none.
fn hut(rules: &GameRuleset, quest: Option<QuestSetup>) -> GameState {
    let mut seer = object(rules, "t:seer", AT);
    if let Some(quest) = quest {
        seer.holds = Holds::Quest(Box::new(quest));
    }
    game(rules, vec![seer], |_| {})
}

/// The hut's value (the game's object 0) to red's hero as it stands, or to `owner`'s hero
/// standing there (the hero may stand on the hut's entrance after its visit, so the value is
/// asked of the hut, not of the tile).
fn worth(state: &GameState, rules: &GameRuleset, owner: PlayerId) -> i32 {
    let mut case = Case::new(state, rules);
    case.hero.0.owner = owner;
    case.ask(|a| value(a.asked, 0, AT))
}

/// The computer's consent to the hut's question, red's hero beside it.
fn answer(state: &GameState, rules: &GameRuleset) -> Consent {
    let offer = Offer {
        hero: HERO,
        object_type: rules.adventure().object_type_by_key("t:seer").unwrap(),
        anchor: AT,
        kind: OfferKind::Quest {
            reward: None,
            price: Vec::new(),
        },
    };
    Case::new(state, rules).ask(|a| offered(a, &offer))
}

// covers: CPU-OBJ-015
#[test]
fn a_seers_reward_is_valued_by_its_one_part() {
    let rules = rules();
    let state = hut(&rules, None);
    let case = Case::new(&state, &rules);
    // None: 0. Experience: 0.5 × 1 000 (no Learning).
    assert_eq!(valued(&case, None), 0);
    assert_eq!(valued(&case, Some(RewardRecord::default())), 0);
    assert_eq!(valued(&case, Some(experience(1000))), 500);
    // Its u32 read signed: 2³¹ and above a loss.
    assert_eq!(valued(&case, Some(experience(0xFFFF_FFFE))), -1);
    // Spell points: the Knowledge gain (200) times the points over 20, toward 0.
    let mana = |mana| {
        let reward = hero(HeroReward {
            mana,
            ..HeroReward::default()
        });
        valued(&case, Some(reward))
    };
    assert_eq!(mana(30), 300);
    assert_eq!(mana(-7), -70);
    assert_eq!(mana(1), 10);
    // Morale and luck: their gains as the objects' (CPU-OBJ-002); the luck as luck, the agent's
    // call (the original's value is the resource case's unwritten bytes).
    let gains = case.ask(|a| (morale_gain(a.asked, 1), luck_gain(a.asked, 2)));
    let morale = hero(HeroReward {
        morale: 1,
        ..HeroReward::default()
    });
    let luck = hero(HeroReward {
        luck: 2,
        ..HeroReward::default()
    });
    assert_eq!(
        (valued(&case, Some(morale)), valued(&case, Some(luck))),
        gains
    );
    assert_ne!(gains.1, 0);
    // A resource: its amount times the owner's weight, truncated: 3 gems 4, 1 000 gold 100.
    assert_eq!(valued(&case, Some(resource(GEMS, 3))), 4);
    assert_eq!(valued(&case, Some(resource(GOLD, 1000))), 100);
    // A primary skill: Attack and Defense by levels (2 × 0.5 × 1 000), the others by the gains.
    let primary = |primary| {
        let reward = hero(HeroReward {
            primary,
            ..HeroReward::default()
        });
        valued(&case, Some(reward))
    };
    assert_eq!(primary([2, 0, 0, 0]), 1000);
    assert_eq!(primary([0, 3, 0, 0]), 1500);
    assert_eq!(primary([0, 0, 3, 0]), 300);
    assert_eq!(primary([0, 0, 0, 2]), 400);
    // A creature: its AI value times the count's low 16 bits, signed (the imp's 10, the gog's
    // 40).
    let creatures = |creature, count| {
        let reward = RewardRecord {
            creatures: vec![ArmyStack {
                slot: 0,
                creature,
                count,
            }],
            ..RewardRecord::default()
        };
        valued(&case, Some(reward))
    };
    assert_eq!(creatures(GOG, 3), 120);
    assert_eq!(creatures(IMP, 70_000), 44_640);
    assert_eq!(creatures(IMP, 40_000), -255_360);
    // An artifact: its value to the player (at least 10); with a full backpack 0.
    let ring = hero(HeroReward {
        artifacts: vec![RING],
        ..HeroReward::default()
    });
    let to_player = case.ask(|a| {
        let asked = a.asked;
        let weights = (asked.record, asked.hero.weights);
        let heroes = artifacts::players_heroes(&state, &rules, weights, (RED, &[]));
        artifacts::value_to_player(&heroes, ArtifactInstance::from(RING))
    });
    assert!(to_player >= 10);
    assert_eq!(valued(&case, Some(ring.clone())), to_player);
    let mut full = Case::new(&state, &rules);
    full.hero.1.backpack = vec![ArtifactInstance::from(RING); 64];
    assert_eq!(valued(&full, Some(ring)), 0);
}

// covers: CPU-OBJ-015
#[test]
fn a_seers_skill_and_spell_are_valued_as_the_hero_would_learn_them() {
    let rules = rules();
    let state = hut(&rules, None);
    let skill = SkillId::from_raw(1);
    let reward = |level| {
        Some(hero(HeroReward {
            skills: vec![(skill, level)],
            ..HeroReward::default()
        }))
    };
    // A new skill the computer would take (the fixture's): its value.
    let mut case = Case::new(&state, &rules);
    case.hero.1.skills.retain(|&(s, _)| s != skill);
    let (takes, value) = case.ask(|a| {
        let reads = super::super::visits::reads(a.asked);
        let details = &case.hero.1;
        (
            h3_heroes::computer_takes_new_skill(details, rules.core(), &reads, skill),
            h3_heroes::computer_skill_value(details, rules.core(), &reads, skill),
        )
    });
    assert!(takes && value != 0);
    assert_eq!(valued(&case, reward(1)), value);
    // Eight skills known: a new one 0.
    let mut eight = Case::new(&state, &rules);
    eight.hero.1.skills = (2..10).map(|s| (SkillId::from_raw(s), 1)).collect();
    assert_eq!(valued(&eight, reward(3)), 0);
    // Known at Basic: a reward at Basic 0, at Advanced its value from the hero's level, no take
    // test.
    let mut known = Case::new(&state, &rules);
    known.hero.1.skills.retain(|&(s, _)| s != skill);
    known.hero.1.skills.push((skill, 1));
    assert_eq!(valued(&known, reward(1)), 0);
    let next = known.ask(|a| {
        let reads = super::super::visits::reads(a.asked);
        h3_heroes::computer_skill_value(&known.hero.1, rules.core(), &reads, skill)
    });
    assert_ne!(next, 0);
    assert_eq!(valued(&known, reward(2)), next);
    assert_eq!(valued(&known, reward(3)), next);
    // A spell: no book, nothing; with the book as an offered spell's; above Wisdom + 2 nothing.
    let spell = |id| {
        Some(hero(HeroReward {
            spells: vec![SpellId::from_raw(id)],
            ..HeroReward::default()
        }))
    };
    assert_eq!(valued(&case, spell(0)), 0);
    let mut booked = Case::new(&state, &rules);
    let book = ArtifactTypeId::from_raw(0);
    let at = h3_heroes::first_position(&booked.hero.1, rules.core(), book).unwrap();
    booked.hero.1.worn[at.0] = Some(book.into());
    let gain = booked.ask(|a| learnable_spell(a.asked, SpellId::from_raw(0)));
    assert_ne!(gain, 0);
    assert_eq!(valued(&booked, spell(0)), gain);
    assert_eq!(valued(&booked, spell(2)), 0);
}

// covers: CPU-OBJ-015, CPU-OBJ-001, ADV-QST-006
#[test]
fn a_seers_hut_is_its_reward_unseen_and_its_reward_less_its_price_seen() {
    let rules = rules();
    // The class.
    let seer = rules.adventure().object_type_by_key("t:seer").unwrap();
    let kind = &rules.adventure().object_type(seer).unwrap().kind;
    assert_eq!(Class::of(kind), Class::SeerHut);
    assert_eq!(Class::SeerHut.number(), 83);
    // Not visited by the hero's owner: the reward's value, at least 20, whatever the quest asks
    // and whether the hut holds one.
    let reward = Some(experience(1000));
    let high = hut(&rules, Some(quest(Mission::Level(50), reward.clone())));
    assert_eq!(worth(&high, &rules, RED), 500);
    // The object value of its tile, red's hero beside it, by its class.
    assert_eq!(Case::new(&high, &rules).value(AT, 0), (500, 0));
    let small = RewardRecord {
        creatures: vec![ArmyStack {
            slot: 0,
            creature: IMP,
            count: 1,
        }],
        ..RewardRecord::default()
    };
    let cheap = hut(&rules, Some(quest(Mission::Level(1), Some(small))));
    assert_eq!(worth(&cheap, &rules, RED), 20);
    assert_eq!(worth(&hut(&rules, None), &rules, RED), 20);
    // Visited: the check fails (a level of 50), 0; an empty hut 0.
    let mut seen = high.clone();
    play(&mut seen, &rules, walk(&[AT]));
    assert!(seen.adventure().quest(0).unwrap().visited_by(RED));
    assert_eq!(worth(&seen, &rules, RED), 0);
    assert_eq!(worth(&seen, &rules, PlayerId::new(1)), 500);
    let mut empty = hut(&rules, None);
    play(&mut empty, &rules, walk(&[AT]));
    assert_eq!(worth(&empty, &rules, RED), 0);
    // Past its deadline (0: expired on day 1): unseen its reward, seen 0.
    let expired = QuestSetup {
        deadline: Some(0),
        ..quest(Mission::Level(1), reward.clone())
    };
    let mut late = hut(&rules, Some(expired));
    assert_eq!(worth(&late, &rules, RED), 500);
    play(&mut late, &rules, walk(&[AT]));
    assert_eq!(worth(&late, &rules, RED), 0);
    // Visited and passing: the reward less the price (a level mission's 0), then completed: 0
    // to red, its reward to a player that never came.
    let mut low = hut(&rules, Some(quest(Mission::Level(1), reward.clone())));
    play(&mut low, &rules, walk(&[AT]));
    assert_eq!(worth(&low, &rules, RED), 500);
    play(
        &mut low,
        &rules,
        GameCommand::Answer(Answer::Offer(Consent::Accept)),
    );
    assert!(!low.adventure().quest(0).unwrap().held);
    assert_eq!(worth(&low, &rules, RED), 0);
    assert_eq!(worth(&low, &rules, PlayerId::new(1)), 500);
    // A resources mission: the player's gold checked, its weighted cost the price.
    let gold = hut(&rules, None).treasury(RED).unwrap()[GOLD.index()];
    let paying = |amount: u32| {
        let mission = Mission::Resources(vec![(GOLD, amount)]);
        let mut state = hut(&rules, Some(quest(mission, reward.clone())));
        play(&mut state, &rules, walk(&[AT]));
        worth(&state, &rules, RED)
    };
    let weighted = i32::try_from(gold / 10).unwrap();
    assert_eq!(paying(gold), 500 - weighted);
    assert_eq!(paying(gold + 1), 0);
}

// covers: CPU-OBJ-015, ADV-QST-004
#[test]
fn the_computer_completes_a_seers_quest_when_its_reward_outweighs_its_price() {
    let rules = rules();
    let reward = Some(experience(1000));
    // A level mission (price 0): its reward worth 500, completed; a hut without a reward never.
    let level = hut(&rules, Some(quest(Mission::Level(1), reward.clone())));
    assert_eq!(answer(&level, &rules), Consent::Accept);
    let bare = hut(&rules, Some(quest(Mission::Level(1), None)));
    assert_eq!(answer(&bare, &rules), Consent::Decline);
    // Its check failing, or past its deadline: declined (the visit's own tests).
    let high = hut(&rules, Some(quest(Mission::Level(50), reward.clone())));
    assert_eq!(answer(&high, &rules), Consent::Decline);
    let expired = QuestSetup {
        deadline: Some(0),
        ..quest(Mission::Level(1), reward)
    };
    assert_eq!(
        answer(&hut(&rules, Some(expired)), &rules),
        Consent::Decline
    );
    assert_eq!(answer(&hut(&rules, None), &rules), Consent::Decline);
    // A resources mission of all red's gold (its price a tenth of it): a reward of twice the
    // gold is worth more, of as much is not above it.
    let gold = hut(&rules, None).treasury(RED).unwrap()[GOLD.index()];
    let traded = |amount: u32| {
        let mission = Mission::Resources(vec![(GOLD, gold)]);
        let reward = resource(GOLD, i32::try_from(amount).unwrap());
        answer(&hut(&rules, Some(quest(mission, Some(reward)))), &rules)
    };
    assert_eq!(traded(2 * gold), Consent::Accept);
    assert_eq!(traded(gold), Consent::Decline);
}
