//! Tests of the computer's answers (E31 T4a) on the object values' fixture: the offers by kind,
//! the guarded visits by the fight answer, the joins, the Tree, the Tomb, the chest, the Arena and
//! the Schools; through `choose` the plumbing (an offer, a choice, another decision, no turn).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Choice, ChoiceKind, Offer, OfferKind, Pos};
use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::PrimarySkill;
use h3_kernel::arith::SignedX87;
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::choose;
use crate::computer::memory::{Marks, Memory, Pass, Turn};
use crate::computer::objects::tests::{
    Case, army, game, index, object, play, rules, shared, tenths, tile, walk,
};
use crate::computer::start::Record;
use crate::{Answer, ArenaChoice, ChestChoice, Consent, GameCommand, GameRuleset, GameState};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const GOLD: ResourceId = ResourceId::from_raw(0);
const GEMS: ResourceId = ResourceId::from_raw(5);
/// The tile beside red's hero the plumbing's objects stand on.
const AT: Pos = Pos::new(1, 0, 0);

/// A memory holding red's turn of the day, its first pass, its hero done.
fn memory(state: &GameState) -> Memory {
    let turn = Turn {
        day: state.day(),
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: vec![HERO],
        record: Record {
            markets: 1,
            ..Record::default()
        },
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    memory
}

/// Red's command by [`choose`].
fn chosen_by(state: &GameState, rules: &GameRuleset) -> Option<GameCommand> {
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    choose(state, rules, RED, &mut memory(state), &mut rng)
}

/// The offer `kind` of the shared game's object `k` to red's hero.
fn offer(rules: &GameRuleset, k: &str, kind: OfferKind) -> Offer {
    Offer {
        hero: HERO,
        object_type: rules.adventure().object_type_by_key(k).unwrap(),
        anchor: tile(k),
        kind,
    }
}

/// The offer `kind` of an object of type `k` the shared game does not hold, to red's hero.
fn elsewhere(case: &Case<'_>, rules: &GameRuleset, k: &str, kind: OfferKind) -> Option<Consent> {
    let offer = Offer {
        hero: HERO,
        object_type: rules.adventure().object_type_by_key(k).unwrap(),
        anchor: Pos::new(11, 11, 0),
        kind,
    };
    case.ask(|a| Some(offered(a, &offer)))
}

/// The choice `kind` of the shared game's object `k` to red's hero.
fn choice(rules: &GameRuleset, k: &str, kind: ChoiceKind) -> Choice {
    Choice {
        hero: HERO,
        object_type: rules.adventure().object_type_by_key(k).unwrap(),
        anchor: tile(k),
        kind,
    }
}

/// `case`'s hero moved beside the shared game's object `k` (the tile above it, below for the
/// last row's): where a step onto it visits it from.
fn beside(case: &mut Case<'_>, k: &str) {
    let at = tile(k);
    case.hero.0.pos = Pos::new(at.x, if at.y == 8 { 9 } else { at.y - 1 }, 0);
}

/// The case's consent to the shared game's object `k`'s offer `kind`, its hero beside it.
fn consent(case: &mut Case<'_>, rules: &GameRuleset, k: &str, kind: OfferKind) -> Option<Consent> {
    beside(case, k);
    let offer = offer(rules, k, kind);
    case.ask(|a| Some(offered(a, &offer)))
}

// covers: CPU-ANS-005, CPU-TRN-001
#[test]
fn choose_answers_an_offer_and_a_choice_and_leaves_the_rest_to_the_default() {
    let rules = rules();
    // A Warrior's Tomb beside red's hero, its backpack empty: searched.
    let mut tomb = game(&rules, vec![object(&rules, "t:tomb", AT)], |_| {});
    play(&mut tomb, &rules, walk(&[AT]));
    assert!(tomb.decision(RED).is_some());
    let accept = GameCommand::Answer(Answer::Offer(Consent::Accept));
    assert_eq!(chosen_by(&tomb, &rules), Some(accept));
    // Without the day's turn in the memory the answer is the default's.
    assert_eq!(answer(&tomb, &rules, RED, &Memory::new()), None);
    // The Arena: Attack 3 above Defense 1, so the Defense.
    let mut arena = game(&rules, vec![object(&rules, "t:arena", AT)], |setup| {
        setup.heroes[0].details.primary = Some([3, 1, 0, 0]);
    });
    play(&mut arena, &rules, walk(&[AT]));
    assert!(arena.choice(RED).is_some());
    let defense = GameCommand::Answer(Answer::Arena(ArenaChoice::Defense));
    assert_eq!(chosen_by(&arena, &rules), Some(defense));
    // Another decision (a battle with a pile's guards, which ask nothing): no answer here.
    let mut pile = object(&rules, "t:pile", AT);
    pile.guards = Some(h3_adventure::Guards {
        army: army(&[(IMP, 1)]),
        question: false,
    });
    let mut fought = game(&rules, vec![pile], |_| {});
    play(&mut fought, &rules, walk(&[AT]));
    assert!(fought.has_decision(RED));
    assert!(fought.decision(RED).is_none() && fought.choice(RED).is_none());
    assert_eq!(answer(&fought, &rules, RED, &memory(&fought)), None);
}

// covers: CPU-ANS-002, CPU-ANS-005
#[test]
fn the_dialogs_without_a_question_the_free_join_and_the_hire() {
    let rules = rules();
    let state = shared(&rules, |_| {});
    let mut case = Case::new(&state, &rules);
    let price = vec![(GOLD, 1000)];
    let reveal = OfferKind::Reveal {
        price: price.clone(),
    };
    assert_eq!(
        consent(&mut case, &rules, "t:chart", reveal),
        Some(Consent::Decline)
    );
    let boat = OfferKind::Boat { price };
    assert_eq!(
        elsewhere(&case, &rules, "t:shipyard", boat),
        Some(Consent::Decline)
    );
    assert_eq!(
        elsewhere(&case, &rules, "t:guard", OfferKind::Pass),
        Some(Consent::Accept)
    );
    assert_eq!(
        consent(&mut case, &rules, "t:monster", OfferKind::Join),
        Some(Consent::Accept)
    );
    let hire = OfferKind::Hire {
        creatures: vec![IMP],
    };
    // A dwelling another player's (here none's) flag holds: declined (CPU-ANS-006).
    assert_eq!(
        consent(&mut case, &rules, "t:hut_dwelling", hire),
        Some(Consent::Decline)
    );
}

// covers: CPU-ANS-001
#[test]
fn a_guarded_visit_goes_ahead_when_its_object_value_is_above_zero() {
    let rules = rules();
    let state = shared(&rules, |_| {});
    let mut case = Case::new(&state, &rules);
    // The box 4 152, the pile 60, the artifact 86, the bank 132, the dwelling 20: taken; the
    // Pyramid 0 and the monster's lost fight: refused.
    let mut refused = 0;
    for (k, kind) in [
        ("t:box", OfferKind::OpenBox),
        ("t:pile", OfferKind::Fight),
        ("t:artifact", OfferKind::Fight),
        ("t:bank", OfferKind::Fight),
        ("t:bank", OfferKind::Search),
        ("t:pyramid", OfferKind::SearchPyramid),
        ("t:monster", OfferKind::Pursue),
        (
            "t:hut_dwelling",
            OfferKind::Guarded {
                creature: IMP,
                count_word: 0,
            },
        ),
    ] {
        let value = case.value(tile(k), 0).0;
        let yes = if value > 0 {
            Consent::Accept
        } else {
            Consent::Decline
        };
        assert_eq!(
            consent(&mut case, &rules, k, kind),
            Some(yes),
            "{k}: {value}"
        );
        refused += usize::from(yes == Consent::Decline);
    }
    assert_eq!(refused, 2);
    // A hero standing on the tile values the object under it, not itself.
    let pos = tile("t:box");
    case.hero.0.pos = pos;
    let under = case.ask(|a| objects::visit_answer(a, pos));
    assert_eq!(under, case.value(pos, 0).0);
    // No object of the offer's type beside the hero: declined.
    case.hero.0.pos = Pos::new(11, 11, 0);
    let lost = offer(&rules, "t:box", OfferKind::OpenBox);
    assert_eq!(case.ask(|a| offered(a, &lost)), Consent::Decline);
}

// covers: CPU-ANS-002
#[test]
fn a_join_for_gold_is_taken_when_the_group_less_its_price_beats_the_fight() {
    let rules = rules();
    let state = shared(&rules, |_| {});
    let mut case = Case::new(&state, &rules);
    // The monster's 30 imps over seven slots, worth 10 each: 300; 50 gogs win against them.
    let spread = army(&[
        (IMP, 4),
        (IMP, 4),
        (IMP, 4),
        (IMP, 4),
        (IMP, 4),
        (IMP, 5),
        (IMP, 5),
    ]);
    case.hero.0.army = army(&[(GOG, 50)]);
    let fight = case.fight(&spread, tile("t:monster"));
    assert!((0..100).contains(&fight), "{fight}");
    // Taken at 0 and 1 000 gold (300 and 200 kept), refused at 3 000 and 10 000 (0, -700).
    for price in [0_u32, 1000, 3000, 10_000] {
        let kept = SignedX87::int(300)
            .minus(tenths(1).times(SignedX87::int(price.into())))
            .ftol();
        let yes = if kept > fight {
            Consent::Accept
        } else {
            Consent::Decline
        };
        let kind = OfferKind::JoinForGold {
            price: vec![(GOLD, price)],
        };
        assert_eq!(
            consent(&mut case, &rules, "t:monster", kind),
            Some(yes),
            "{price}"
        );
    }
    // No monster at the offer's tile: declined.
    let kind = OfferKind::JoinForGold { price: Vec::new() };
    assert_eq!(
        consent(&mut case, &rules, "t:pile", kind),
        Some(Consent::Decline)
    );
}

// covers: ADV-QST-004, CPU-ANS-005, CPU-OBJ-015
#[test]
fn a_quest_guards_question_is_accepted_a_seers_weighed_on_its_hut() {
    let rules = rules();
    let state = shared(&rules, |_| {});
    let case = Case::new(&state, &rules);
    let asked = |k: &str, price: Vec<(ResourceId, u32)>| {
        let kind = OfferKind::Quest {
            reward: None,
            price,
        };
        elsewhere(&case, &rules, k, kind)
    };
    // A Quest Guard's, priced or not: completed at once (E12 T18a).
    assert_eq!(asked("t:quest_guard", Vec::new()), Some(Consent::Accept));
    let priced = asked("t:quest_guard", vec![(GOLD, 900)]);
    assert_eq!(priced, Some(Consent::Accept));
    // A Seer's Hut's weighs its hut's reward and quest (E12 T18b, `objects/seer/tests.rs`): one
    // the game does not hold, declined.
    assert_eq!(asked("t:seer", Vec::new()), Some(Consent::Decline));
}

// covers: CPU-ANS-003, CPU-ANS-005
#[test]
fn the_trees_price_the_tombs_search_and_the_chests_gold() {
    let rules = rules();
    let state = shared(&rules, |_| {});
    let mut case = Case::new(&state, &rules);
    // A level's experience (1 000 at level 1) at 0.5: 500, against 10 gems at 1.4 (paid), 2 000
    // gold at 0.1 (paid) and 6 000 gold (600: not paid).
    let next = h3_heroes::next_level_experience(&case.hero.1, rules.core());
    assert_eq!(next, 1000);
    for (price, yes) in [
        (vec![(GEMS, 10)], Consent::Accept),
        (vec![(GOLD, 2000)], Consent::Accept),
        (vec![(GOLD, 6000)], Consent::Decline),
        (Vec::new(), Consent::Decline),
    ] {
        let kind = OfferKind::Gift { price };
        assert_eq!(consent(&mut case, &rules, "t:tree", kind), Some(yes));
    }
    // The Warrior's Tomb: searched, unless the backpack is full.
    assert_eq!(
        consent(&mut case, &rules, "t:tomb", OfferKind::Search),
        Some(Consent::Accept)
    );
    let ring = h3_content::ArtifactTypeId::from_raw(4);
    case.hero.1.backpack = vec![ring.into(); BACKPACK];
    assert_eq!(
        consent(&mut case, &rules, "t:tomb", OfferKind::Search),
        Some(Consent::Decline)
    );
    // A chest: 1 000 gold at 0.1 (100) against 1 500 experience at 0.5 (750): the experience;
    // 500 experience (250) against 3 000 gold (300): the gold.
    let chest = |gold, experience| {
        choice(
            &rules,
            "t:chest",
            ChoiceKind::Chest {
                gold: (GOLD, gold),
                experience,
            },
        )
    };
    let pick = |c: &Choice| case.ask(|a| chosen(a, c));
    assert_eq!(
        pick(&chest(1000, 1500)),
        Answer::Chest(ChestChoice::Experience)
    );
    assert_eq!(pick(&chest(3000, 500)), Answer::Chest(ChestChoice::Gold));
}

// covers: CPU-ANS-004
#[test]
fn the_arena_and_the_school_of_war_take_the_lower_skill_and_the_school_of_magic_the_gain() {
    let rules = rules();
    let state = shared(&rules, |_| {});
    let mut case = Case::new(&state, &rules);
    let attack_defense = [PrimarySkill::Attack, PrimarySkill::Defense];
    let arena = choice(
        &rules,
        "t:arena",
        ChoiceKind::Primary {
            skills: attack_defense,
            amount: 2,
            price: Vec::new(),
            leave: false,
        },
    );
    // Each byte read signed and held to 0..99; the second only when the first is above it.
    for (primary, pick) in [
        ([1, 1], ArenaChoice::Attack),
        ([2, 1], ArenaChoice::Defense),
        ([1, 2], ArenaChoice::Attack),
        ([200, 5], ArenaChoice::Attack),
        ([120, 99], ArenaChoice::Attack),
        ([120, 98], ArenaChoice::Defense),
    ] {
        case.hero.1.primary[..2].copy_from_slice(&primary);
        assert_eq!(
            case.ask(|a| chosen(a, &arena)),
            Answer::Arena(pick),
            "{primary:?}"
        );
    }
    // The School of War: 1 000 gold at 0.1 (100) against a level at 0.5 (500): the lower skill.
    let war = choice(
        &rules,
        "t:war_school",
        ChoiceKind::Primary {
            skills: attack_defense,
            amount: 1,
            price: vec![(GOLD, 1000)],
            leave: true,
        },
    );
    case.hero.1.primary[..2].copy_from_slice(&[4, 2]);
    assert_eq!(
        case.ask(|a| chosen(a, &war)),
        Answer::School(SchoolChoice::Second)
    );
    case.hero.1.primary[..2].copy_from_slice(&[2, 4]);
    assert_eq!(
        case.ask(|a| chosen(a, &war)),
        Answer::School(SchoolChoice::First)
    );
    // The School of Magic: worth 100 (Knowledge's 200 less 100): Knowledge, the greater gain.
    let magic = choice(
        &rules,
        "t:school",
        ChoiceKind::Primary {
            skills: [PrimarySkill::Power, PrimarySkill::Knowledge],
            amount: 1,
            price: vec![(GOLD, 1000)],
            leave: true,
        },
    );
    beside(&mut case, "t:school");
    assert_eq!(
        case.ask(|a| chosen(a, &magic)),
        Answer::School(SchoolChoice::Second)
    );
    // Gold at 1.0: the School of War keeps it (1 000 above 500), the School of Magic is worth
    // less than 0; both leave.
    case.weights[0] = tenths(10);
    assert_eq!(
        case.ask(|a| chosen(a, &war)),
        Answer::School(SchoolChoice::Leave)
    );
    assert_eq!(
        case.ask(|a| chosen(a, &magic)),
        Answer::School(SchoolChoice::Leave)
    );
    // Spell Power's gain above Knowledge's: Spell Power.
    case.weights[0] = tenths(1);
    let mut power = Case::new(&state, &rules);
    power.weights[0] = tenths(1);
    beside(&mut power, "t:school");
    power.record.heroes.iter_mut().for_each(|(_, values)| {
        values.spells.power = 300;
    });
    assert_eq!(
        power.ask(|a| chosen(a, &magic)),
        Answer::School(SchoolChoice::First)
    );
    let _ = index("t:school");
}

// covers: CPU-ANS-013
/// An own mine's Leave Guards dialog (E31 T4e1): the original shows it to a human visitor alone,
/// so the policy closes it at once, with or without the day's turn in its memory; the close keeps
/// the group (none) on the mine.
#[test]
fn an_own_mines_leave_guards_is_closed_at_once() {
    let rules = rules();
    let mut mine = object(&rules, "t:mine", AT);
    mine.owner = Some(RED);
    let mut state = game(&rules, vec![mine], |_| {});
    play(&mut state, &rules, walk(&[AT]));
    assert!(state.leave_guards(RED).is_some());
    for mut memory in [Memory::new(), memory(&state)] {
        let mut rng = Rng::for_stream(1, StreamId::AGENT);
        let command = choose(&state, &rules, RED, &mut memory, &mut rng);
        assert_eq!(command, Some(GameCommand::Answer(Answer::Close)));
    }
    play(&mut state, &rules, GameCommand::Answer(Answer::Close));
    assert_eq!(state.army_dialog(RED), None);
}
