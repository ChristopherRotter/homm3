//! Tests of a siege with no human side decided at its start (GAM-BAT-018, `AI-QUIRK-7`; E31's
//! quick battle): against the garrison, the town's visitor and its garrison hero, each side winning; the
//! walls the attacker faces; the defending hero without the town's bonuses; the winner's
//! experience without a siege's 500. The other battles' are `crate::tests::quick_battles`.

use alloc::vec;
use alloc::vec::Vec;

use h3_battle::estimate::{EstimateHero, Ground, run, side};
use h3_content::ContentPack;
use h3_contracts::{ArmyStack, BattleResult, BattleSide, FortLevel, HeroId};
use h3_heroes::HeroChange;
use h3_kernel::arith::{SINGLE_BITS, X87};
use h3_kernel::{Rng, StreamId};
use h3_towns::{BuildingsSetup, SlotSet};

use super::held::held_from;
use super::{
    BLUE, BLUE_HERO, DEFENDER_SLOT, HERO, OUTSIDE, RED, T1, captured, garrison, garrisoned,
    siege_rules_edited, siege_setup, stack, standard, step_onto_gate,
};
use crate::{
    Actor, Answer, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, HeroArmy, SkillOffer,
    apply,
};

/// [`super::siege_rules`] with Fight Values (the simulation's worth of a creature) and
/// AI-QUIRK-7 on.
fn quick_rules() -> GameRuleset {
    let worth = |core: &mut ContentPack| {
        for (creature, value) in core.creatures.iter_mut().zip([50, 100]) {
            creature.info.fight_value = value;
        }
    };
    siege_rules_edited("t:quick", worth, |_| {})
}

/// `setup` with every player a computer and red's hero with `imps` imps.
fn computers(rules: &GameRuleset, mut setup: GameSetup, imps: u32) -> GameSetup {
    for player in &mut setup.players {
        player.human = false;
    }
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    setup.heroes[0].army = HeroArmy::Custom(vec![stack(1, imp, imps)]);
    setup
}

/// Red's hero's step onto blue's gate from `before`: the game after, no battle left open, the
/// events and the battle's end told.
fn stormed(rules: &GameRuleset, before: &GameState) -> (GameState, Vec<GameEvent>, BattleResult) {
    let mut after = before.clone();
    let events = step_onto_gate(rules, &mut after);
    assert!(after.battle(RED).is_none() && after.battle(BLUE).is_none());
    let ended = events.iter().find_map(|e| match e {
        GameEvent::BattleEnded { result, .. } => Some(*result),
        _ => None,
    });
    (after, events, ended.unwrap())
}

/// The experience `events` tell `of` gained.
fn gained(events: &[GameEvent], of: HeroId) -> Vec<u32> {
    let gain = |e: &GameEvent| match *e {
        GameEvent::HeroChanged {
            hero,
            change: HeroChange::GainExperience(gained),
            ..
        } if hero == of => Some(gained),
        _ => None,
    };
    events.iter().filter_map(gain).collect()
}

/// The hit points of `army`.
fn hit_points(rules: &GameRuleset, army: &[ArmyStack]) -> u32 {
    let of = |s: &ArmyStack| s.count * rules.battle().creature(s.creature).unwrap().hit_points;
    army.iter().map(of).sum()
}

// covers: GAM-BAT-018, TWN-SIE-001, TWN-CAP-003, TWN-SIE-006
#[test]
fn a_quick_siege_of_a_garrison_captures_the_town_or_leaves_its_survivors() {
    let rules = quick_rules();
    for neutral in [false, true] {
        for fort in [false, true] {
            let at = |imps| {
                let setup = computers(&rules, garrisoned(&rules, neutral, fort), imps);
                GameState::new(&rules, &setup, 7).unwrap()
            };
            // Won: captured in the same command, the attacker outside; the garrison's hit points
            // as experience, none of a siege's 500.
            let before = at(60);
            let (after, events, result) = stormed(&rules, &before);
            assert_eq!(result, BattleResult::Victory(BattleSide::Attacker));
            assert!(captured(&events), "{events:?}");
            assert_eq!(after.adventure().owner(1), Some(RED));
            assert_eq!(after.adventure().hero(HERO).unwrap().pos, OUTSIDE);
            assert!(garrison(&after).is_empty());
            let beaten = hit_points(&rules, garrison(&before));
            assert_eq!(gained(&events, HERO), [beaten]);
            // Lost: the town stands with what the simulation left of its garrison.
            let before = at(1);
            let (after, events, result) = stormed(&rules, &before);
            assert_eq!(result, BattleResult::Victory(BattleSide::Defender));
            assert!(!captured(&events));
            assert_eq!(after.adventure().owner(1), before.adventure().owner(1));
            assert_eq!(after.adventure().hero(HERO), None);
            let [left] = garrison(&after) else {
                panic!("{:?}", garrison(&after));
            };
            let [held] = garrison(&before) else {
                panic!("{:?}", garrison(&before));
            };
            assert_eq!((left.slot, left.creature), (held.slot, held.creature));
            assert!((1..=held.count).contains(&left.count));
        }
    }
}

/// The attacker's side of the simulation faces the town's walls and the defender's none; both on
/// the entrance's ground: what each side keeps is that simulation's, and for some army another
/// than without the walls.
// covers: GAM-BAT-018
#[test]
fn a_quick_siege_s_attacker_faces_the_walls() {
    let rules = quick_rules();
    let part = rules.battle();
    let mut walls_told = 0;
    for imps in 1..=24 {
        let setup = computers(&rules, garrisoned(&rules, false, true), imps);
        let before = GameState::new(&rules, &setup, 7).unwrap();
        let hero = before.battle_hero(&rules, HERO).unwrap();
        let own = EstimateHero {
            hero: &hero,
            spells: &[],
        };
        let armies = [
            before.adventure().hero(HERO).unwrap().army.clone(),
            garrison(&before).to_vec(),
        ];
        // The simulation by the module's own parts, the attacker facing `walls`.
        let left = |walls| {
            let mut rng = Rng::for_stream(before.stream(RED).next_u64(), StreamId::BATTLE);
            let [a, d] = [(); 2].map(|()| {
                let hundredths = rng.range_inclusive(75, 125);
                X87::ratio(hundredths, 100, SINGLE_BITS).unwrap()
            });
            let ground = Ground {
                battlefield: None,
                no_casting: false,
            };
            let mut red = side(part, &armies[0], a, (Some(own), None), walls, ground);
            let none = FortLevel::None;
            let mut blue = side(part, &armies[1], d, (None, Some(own)), none, ground);
            run(part, &mut red, &mut blue);
            [red.survivors(&armies[0]), blue.survivors(&armies[1])]
        };
        let (after, ..) = stormed(&rules, &before);
        let red = after.adventure().hero(HERO);
        let kept = [
            red.map(|hero| hero.army.clone()).unwrap_or_default(),
            garrison(&after).to_vec(),
        ];
        assert_eq!(kept, left(FortLevel::Fort), "{imps}");
        walls_told += u32::from(kept != left(FortLevel::None));
    }
    assert!(walls_told > 0);
}

// covers: GAM-BAT-018, TWN-SIE-002, TWN-SIE-004, TWN-SET-005
#[test]
fn a_quick_siege_of_a_visitor_is_simulated_without_the_town_s_bonuses() {
    let rules = quick_rules();
    let built = |slots: SlotSet| BuildingsSetup::Custom {
        built: slots,
        forbidden: SlotSet::EMPTY,
    };
    let storm = |buildings, imps| {
        let setup = computers(&rules, siege_setup(&rules, true, buildings), imps);
        let before = GameState::new(&rules, &setup, 7).unwrap();
        let (after, events, result) = stormed(&rules, &before);
        (before, after, events, result)
    };
    // The building that raises a siege's defending hero (20 attack, 150 spell points) changes
    // nothing: the simulation reads the hero's own record.
    for imps in [1, 8, 60] {
        let [plain, raised] = [SlotSet::EMPTY, SlotSet::EMPTY.with(DEFENDER_SLOT)].map(|slots| {
            let (_, after, _, result) = storm(built(slots), imps);
            let armies = [HERO, BLUE_HERO].map(|hero| {
                let on_map = after.adventure().hero(hero);
                on_map.map(|hero| hero.army.clone())
            });
            (armies, result, after.hero(BLUE_HERO).unwrap().mana)
        });
        assert_eq!(plain, raised);
    }
    // Won: the visitor leaves, the town is captured in the same command.
    let (_, after, events, result) = storm(standard(false), 60);
    assert_eq!(result.winner(), Some(BattleSide::Attacker));
    assert!(captured(&events), "{events:?}");
    assert_eq!(after.adventure().hero(BLUE_HERO), None);
    assert_eq!(after.adventure().hero(HERO).unwrap().pos, OUTSIDE);
    assert!(garrison(&after).is_empty());
    // Lost: the visitor and the town stay.
    let (_, after, events, result) = storm(standard(false), 1);
    assert_eq!(result.winner(), Some(BattleSide::Defender));
    assert!(!captured(&events));
    assert_eq!(after.adventure().hero(HERO), None);
    assert_eq!(after.adventure().town_visitor(T1), Some(BLUE_HERO));
    assert_eq!(after.adventure().owner(1), Some(BLUE));
}

// covers: GAM-BAT-018, TWN-SIE-001, TWN-CAP-003
#[test]
fn a_quick_siege_of_a_garrison_hero_ends_as_a_fought_one() {
    let rules = quick_rules();
    for (imps, wins) in [(4000, true), (1, false)] {
        let setup = computers(&rules, siege_setup(&rules, true, standard(false)), imps);
        let (before, army) = held_from(&rules, &setup);
        let (after, events, result) = stormed(&rules, &before);
        assert_eq!(result.winner() == Some(BattleSide::Attacker), wins);
        assert_eq!(after.adventure().hero(HERO).is_some(), wins);
        let held = after.adventure().town_hero(T1);
        assert_eq!(held.is_none(), wins);
        if let Some(held) = held {
            assert_eq!(after.adventure().owner(1), Some(BLUE));
            assert!(held.army.iter().map(|s| s.count).sum::<u32>() > 0);
            assert!(held.army.len() <= army.len());
        } else {
            // Red's levels first, then the capture.
            let mut after = after;
            let mut events = events;
            while after.level_up(RED).is_some() {
                let answer = GameCommand::Answer(Answer::LevelUp(SkillOffer::First));
                let red = Actor::Player(RED);
                apply(&mut after, &rules, red, answer, &mut events).unwrap();
            }
            assert!(captured(&events), "{events:?}");
            assert_eq!(after.adventure().owner(1), Some(RED));
        }
    }
}
