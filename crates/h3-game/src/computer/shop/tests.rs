//! Tests of the computer's purchases at its visits (E31 T4b) on the object values' fixture (the
//! imp level 2 at 50 gold worth 10, the gog level 0 at 100 gold worth 40, the cart 100 gold and a
//! gem; red's hero with its imps on (0, 0), the object on (1, 0); 2 000 gold): through `choose`
//! with red's turn in its memory, each object's question and window answered to its close.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Pos, SearchFog};
use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId};
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::choose;
use crate::computer::errand::{Errand, Routine};
use crate::computer::memory::{Marks, Memory, Pass, Reader, Turn};
use crate::computer::objects::tests::{BIG, Case, army, game, object, play, rules, rules_in, walk};
use crate::computer::start::Record;
use crate::{
    Consent, DecisionView, GameCommand, GameRuleset, GameSetup, GameState, HeroArmy, HireAnswer,
    MarketAnswer, Viewer, observe,
};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const GEMS: ResourceId = ResourceId::from_raw(5);
const GOLD: ResourceId = ResourceId::from_raw(0);
/// The tile beside red's hero the objects stand on.
const AT: Pos = Pos::new(1, 0, 0);

/// A memory holding red's turn of the day, its first pass, its hero done.
fn turn_memory(state: &GameState) -> Memory {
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

/// The game with the object `k` at [`AT`], `edit` made to its setup, red's hero stepped onto it.
fn visited(rules: &GameRuleset, k: &str, edit: impl FnOnce(&mut GameSetup)) -> GameState {
    let mut state = game(rules, vec![object(rules, k, AT)], edit);
    play(&mut state, rules, walk(&[AT]));
    state
}

/// Red's commands by `choose`, each applied, while it has a decision or an errand.
fn answered(state: &mut GameState, rules: &GameRuleset, memory: &mut Memory) -> Vec<GameCommand> {
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let mut out = Vec::new();
    for _ in 0..40 {
        let errand = memory
            .today(state.day())
            .is_some_and(|turn| turn.errand.is_some());
        if !state.has_decision(RED) && !errand {
            break;
        }
        let command = choose(state, rules, RED, memory, &mut rng).unwrap();
        play(state, rules, command.clone());
        out.push(command);
    }
    out
}

/// An answer as a command.
fn said(answer: Answer) -> GameCommand {
    GameCommand::Answer(answer)
}

/// The hire question's answer.
fn consent(yes: bool) -> GameCommand {
    said(Answer::Offer(if yes {
        Consent::Accept
    } else {
        Consent::Decline
    }))
}

/// A hire dialog's purchase.
fn buy(creature: CreatureTypeId, amount: u32) -> GameCommand {
    said(Answer::Hire(HireAnswer::Buy { creature, amount }))
}

/// Red's hero's army.
fn army_of(state: &GameState) -> Vec<h3_contracts::ArmyStack> {
    state.adventure().hero(HERO).unwrap().army.clone()
}

/// Red's hero with `stacks`.
fn leading(stacks: &[(CreatureTypeId, u32)]) -> impl FnOnce(&mut GameSetup) + '_ {
    move |setup| setup.heroes[0].army = HeroArmy::Custom(army(stacks))
}

// covers: CPU-ANS-006
#[test]
fn a_dwelling_and_a_camp_are_bought_from_as_the_plans_run() {
    let rules = rules();
    // The imps' dwelling (4 imps at 50 gold), flagged at the visit: its question taken, the 4
    // bought into the hero's imps (the dialog of one creature closes itself).
    let mut state = visited(&rules, "t:hut_dwelling", |_| {});
    let mut memory = turn_memory(&state);
    let commands = answered(&mut state, &rules, &mut memory);
    assert_eq!(commands, vec![consent(true), buy(IMP, 4)]);
    let imps = h3_contracts::ArmyStack {
        slot: 1,
        creature: IMP,
        count: 13,
    };
    assert_eq!(army_of(&state), vec![imps]);
    assert_eq!(state.treasury(RED).unwrap()[0], 2000 - 4 * 50);
    // Without gold nothing is bought: the question declined.
    let mut poor = visited(&rules, "t:hut_dwelling", |_| {});
    poor.set_resource(RED, GOLD, 0);
    let mut memory = turn_memory(&poor);
    assert_eq!(
        answered(&mut poor, &rules, &mut memory),
        vec![consent(false)]
    );
    // The camp's 4 gogs, paid.
    let mut camp = visited(&rules, "t:camp", |_| {});
    let mut memory = turn_memory(&camp);
    let commands = answered(&mut camp, &rules, &mut memory);
    assert_eq!(commands, vec![consent(true), buy(GOG, 4)]);
    // Seven stacks of imps: the plan merges them and puts the gogs in a slot it freed, which the
    // hero's army does not have (AI-STUB-38): the dialog opened, then closed.
    let mut full = visited(&rules, "t:camp", leading(&[(IMP, 1); 7]));
    let mut memory = turn_memory(&full);
    let close = said(Answer::Hire(HireAnswer::Close));
    let commands = answered(&mut full, &rules, &mut memory);
    assert_eq!(commands, vec![consent(true), close.clone()]);
    // Two creatures, the gogs of level 1 free: the question taken (the free gogs the plan's
    // best) and the gogs joined by it; the imps bought in the dialog, which closes after.
    let mut pair = visited(&rules, "t:pair_dwelling", leading(&[(IMP, 20), (GOG, 100)]));
    let mut memory = turn_memory(&pair);
    let commands = answered(&mut pair, &rules, &mut memory);
    assert_eq!(commands, vec![consent(true), buy(IMP, 4), close]);
    assert_eq!(army_of(&pair), army(&[(IMP, 24), (GOG, 104)]));
}

// covers: CPU-TRN-007
#[test]
fn a_dwellings_dialog_says_what_is_left_and_a_camps_does_not() {
    // E31 T7c: a camp's emptied stock shows in the player's world, a dwelling's does not.
    let rules = rules();
    let seven = leading(&[(IMP, 1); 7]);
    let mut camp = visited(&rules, "t:camp", seven);
    let mut pair = visited(&rules, "t:pair_dwelling", |_| {});
    let shown = |state: &mut GameState| {
        play(state, &rules, consent(true));
        left(state, &rules, state.hire_dialog(RED).unwrap())
    };
    assert_eq!(shown(&mut camp), None);
    // The free gogs have joined, the 4 imps are for sale.
    let (at, counts) = shown(&mut pair).unwrap();
    assert_eq!(at, AT);
    assert_eq!(counts.iter().sum::<u32>(), 4);
    assert_eq!(counts.len(), 2);
}

// covers: CPU-ANS-007
#[test]
fn a_factory_sells_its_machines_of_value_above_zero() {
    let rules = rules();
    // The cart (the tent's machine, the original's 6) for 100 gold and a gem: with gems and a big
    // army its value is above 0, bought.
    let mut state = visited(&rules, "t:factory", leading(&BIG));
    state.set_resource(RED, GEMS, 20);
    let mut memory = turn_memory(&state);
    let commands = answered(&mut state, &rules, &mut memory);
    let cart = CreatureTypeId::from_raw(2);
    assert_eq!(commands, vec![consent(true), buy(cart, 1)]);
    let tent = ArtifactTypeId::from_raw(6);
    let details = state.hero(HERO).unwrap();
    assert!(details.worn.iter().flatten().any(|i| i.artifact == tent));
    // Without a gem its value is 0: declined.
    let mut poor = visited(&rules, "t:factory", leading(&BIG));
    let mut memory = turn_memory(&poor);
    assert_eq!(
        answered(&mut poor, &rules, &mut memory),
        vec![consent(false)]
    );
    // On Easy: declined too.
    let mut easy = visited(&rules, "t:factory", |setup| {
        setup.difficulty = 0;
        leading(&BIG)(setup);
    });
    easy.set_resource(RED, GEMS, 20);
    let mut memory = turn_memory(&easy);
    assert_eq!(
        answered(&mut easy, &rules, &mut memory),
        vec![consent(false)]
    );
}

// covers: CPU-ANS-008
#[test]
fn a_hill_fort_upgrades_each_stack_it_can_pay_in_slot_order() {
    let rules = rules();
    let upgrade = |slot| said(Answer::HillFort(HillFortAnswer::Upgrade(slot)));
    let leave = said(Answer::HillFort(HillFortAnswer::Leave));
    // 200 imps (2 500 gold at 25 %) beyond the 2 000, 20 imps (250) paid; the gogs have none.
    let stacks = [(IMP, 200), (IMP, 20), (GOG, 100)];
    let mut state = visited(&rules, "t:hill_fort", leading(&stacks));
    let mut memory = turn_memory(&state);
    let commands = answered(&mut state, &rules, &mut memory);
    assert_eq!(commands, vec![upgrade(1), leave.clone()]);
    assert_eq!(army_of(&state), army(&[(IMP, 200), (GOG, 20), (GOG, 100)]));
    assert_eq!(state.treasury(RED).unwrap()[0], 2000 - 250);
    // Two affordable stacks: both, the first slot first.
    let mut two = visited(&rules, "t:hill_fort", leading(&[(IMP, 20), (IMP, 20)]));
    let mut memory = turn_memory(&two);
    let commands = answered(&mut two, &rules, &mut memory);
    assert_eq!(commands, vec![upgrade(0), upgrade(1), leave]);
}

// covers: CPU-ANS-009
#[test]
fn a_black_market_buys_its_best_entries_then_arranges_the_hero() {
    let rules = rules();
    let mut state = visited(&rules, "t:black_market", leading(&BIG));
    state.set_resource(RED, GEMS, 20);
    let open = *state.market(RED).unwrap();
    // The purchase the stock's choice names (the window's prices, the original's resource).
    let mut memory = turn_memory(&state);
    let first = {
        let turn = memory.record_of(state.day()).unwrap().0.clone();
        let buyer = Buyer {
            state: &state,
            rules: &rules,
            player: RED,
            record: &turn,
        };
        black_market(buyer, &open).unwrap()
    };
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let command = choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
    let bought = said(Answer::Market(MarketAnswer::Buy {
        entry: first.0,
        pay: first.1,
    }));
    assert_eq!(command, bought);
    play(&mut state, &rules, command);
    // Then, with nothing left it buys, the window left and the arrangement's errand begun.
    let mut commands = Vec::new();
    loop {
        let command = choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
        play(&mut state, &rules, command.clone());
        let leave = command == said(Answer::Market(MarketAnswer::Leave));
        commands.push(command);
        if leave {
            break;
        }
    }
    let errand = memory.today(state.day()).unwrap().errand.clone();
    assert_eq!(
        errand,
        Some(Errand::of(Routine::Arrange(Arrange::new(HERO, true))))
    );
    // The errand's arrangement is the hero's after its gains (`equip::received`).
    let record = memory.record_of(state.day()).unwrap().0.clone();
    let moves = crate::computer::equip::received(&state, &rules, (RED, &record), HERO);
    let rest: Vec<GameCommand> = moves.iter().map(|step| step.command()).collect();
    let mut given = Vec::new();
    while memory.today(state.day()).unwrap().errand.is_some() {
        match crate::computer::turn::errand(&state, &rules, RED, &mut memory, SearchFog::Computer) {
            Some(command) => {
                play(&mut state, &rules, command.clone());
                given.push(command);
            }
            None => break,
        }
    }
    assert_eq!(given, rest);
    // A full backpack buys nothing and arranges nothing: the window left at once.
    let mut full = visited(&rules, "t:black_market", |setup| {
        let ring = h3_heroes::ArtifactInstance::from(ArtifactTypeId::from_raw(4));
        let positions = h3_heroes::positions(rules.core()).len();
        setup.heroes[0].details.artifacts = Some(crate::HeroArtifactsSetup {
            worn: vec![None; positions],
            backpack: vec![ring; 64],
        });
    });
    let mut memory = turn_memory(&full);
    let commands = answered(&mut full, &rules, &mut memory);
    assert_eq!(commands, vec![said(Answer::Market(MarketAnswer::Leave))]);
    assert_eq!(memory.today(full.day()).unwrap().errand, None);
}

// covers: CPU-ANS-009, ADV-MKT-007
/// E12 T41, four ways (`ADV-QUIRK-92`, AI-QUIRK-1's flag): with one unit less than the human's
/// least price in the treasury, the computer's seat with the flag buys at the original computer's
/// own price; a human's seat the policy plays, or without the flag, buys nothing.
#[test]
fn a_black_market_sells_to_a_computers_seat_at_the_original_computers_price() {
    let leave = said(Answer::Market(MarketAnswer::Leave));
    for (profile, human) in [
        ("t:faithful", false),
        ("t:faithful", true),
        ("t:fixed", false),
        ("t:fixed", true),
    ] {
        let rules = rules_in(profile);
        let mut state = visited(&rules, "t:black_market", |setup| {
            setup.players[0].human = human;
            leading(&BIG)(setup);
        });
        let seen = observe(&state, &rules, Viewer::Player(RED)).decision;
        let Some(DecisionView::Market(view)) = seen else {
            panic!("{seen:?}");
        };
        let least = (view.offers.stock.iter().flat_map(|entry| &entry.prices))
            .filter(|&&(resource, _)| resource == GOLD)
            .map(|&(_, price)| price)
            .min()
            .unwrap();
        let own = profile == "t:faithful" && !human;
        // The human's price of the entry the least is of: one more than the computer's own.
        let paid = if own { least + 1 } else { least } - 1;
        state.set_resource(RED, GOLD, paid);
        let mut memory = turn_memory(&state);
        let mut rng = Rng::for_stream(9, StreamId::AGENT);
        let command = choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
        assert_eq!(command == leave, !own, "{profile} {human} {command:?}");
        play(&mut state, &rules, command);
        assert_eq!(state.treasury(RED).unwrap()[0], if own { 0 } else { paid });
    }
}

// covers: CPU-ANS-009
#[test]
fn the_other_markets_the_tavern_and_the_altar_are_left_at_once() {
    let rules = rules();
    for (k, answer) in [
        ("t:trading_post", Answer::Market(MarketAnswer::Leave)),
        ("t:altar", Answer::Altar(AltarAnswer::Leave)),
        ("t:tavern", Answer::Tavern(TavernAnswer::Close)),
    ] {
        let mut state = visited(&rules, k, |_| {});
        let mut memory = turn_memory(&state);
        assert_eq!(
            answered(&mut state, &rules, &mut memory),
            vec![said(answer)],
            "{k}"
        );
        assert_eq!(memory.today(state.day()).unwrap().errand, None, "{k}");
    }
}

// covers: CPU-ANS-009, CPU-TWN-021
#[test]
fn a_map_university_teaches_while_two_thousand_gold_remain() {
    // The town fixture's part names the gold the University's test reads; its two skills both
    // learned with 5 000 gold, then the 1 000 left: leaving.
    let rules = crate::computer::build::tests::rules_with(|_, _| {});
    let mut state = crate::computer::towns::tests::game(&rules, 5000, |setup| {
        setup.map.objects.push(object(&rules, "t:university", AT));
    });
    play(&mut state, &rules, walk(&[AT]));
    let learn = |slot| said(Answer::University(UniversityAnswer::Buy(slot)));
    let leave = said(Answer::University(UniversityAnswer::Leave));
    let mut memory = turn_memory(&state);
    let commands = answered(&mut state, &rules, &mut memory);
    assert_eq!(commands, vec![learn(0), learn(1), leave.clone()]);
    // With 1 000 gold: leaving at once.
    let mut poor = crate::computer::towns::tests::game(&rules, 0, |setup| {
        setup.map.objects.push(object(&rules, "t:university", AT));
    });
    play(&mut poor, &rules, walk(&[AT]));
    let mut memory = turn_memory(&poor);
    assert_eq!(
        answered(&mut poor, &rules, &mut memory),
        vec![leave.clone()]
    );
    // Without AI-QUIRK-1 (survey §5.5 #32) a skill worth 0 is not bought: the first skill alone
    // (the second, worth 0 to the hero, bought above with the flag).
    let fixed = crate::computer::build::tests::rules_with(|core, _| {
        crate::computer::tests::without_slips(core);
    });
    let mut state = crate::computer::towns::tests::game(&fixed, 5000, |setup| {
        setup.map.objects.push(object(&fixed, "t:university", AT));
    });
    play(&mut state, &fixed, walk(&[AT]));
    let mut memory = turn_memory(&state);
    assert_eq!(
        answered(&mut state, &fixed, &mut memory),
        vec![learn(0), leave]
    );
}

// covers: CPU-ANS-006, CPU-ANS-007, CPU-ANS-009
#[test]
fn what_the_purchases_leave_to_others() {
    let rules = rules();
    // A type that sells nothing through a question; a hire dialog of a town's (its errand's).
    let fort = rules.adventure().object_type_by_key("t:hill_fort").unwrap();
    assert_eq!(shop(&rules, fort), None);
    let town = HireDialog {
        target: HireTarget::Garrison(h3_contracts::TownId::new(0)),
        source: HireSource::Town {
            town: h3_contracts::TownId::new(0),
            index: 0,
        },
    };
    assert_eq!(object_hire(&town), None);
    // A factory's machines read of another kind: none.
    let state = game(&rules, vec![], |_| {});
    let case = Case::new(&state, &rules);
    assert_eq!(case.ask(|a| machine(a.asked, fort)), None);
    // A town's hire dialog open without an errand: nothing here (the default closes it).
    let towns = crate::computer::build::tests::rules_with(|_, _| {});
    let mut recruiting = crate::computer::towns::tests::game(&towns, 5000, |_| {});
    let dwelling = towns.towns().towns()[0]
        .building_by_original_id(30)
        .unwrap();
    let recruit = GameCommand::Town(h3_towns::TownCommand::Recruit {
        town: h3_contracts::TownId::new(0),
        building: dwelling,
    });
    play(&mut recruiting, &towns, recruit);
    assert!(recruiting.hire_dialog(RED).is_some());
    let memory = turn_memory(&recruiting);
    let turn = memory.record_of(recruiting.day()).unwrap();
    assert_eq!(answer(&recruiting, &towns, RED, turn), None);
    // A battle's decision: no purchase, the default's.
    let mut pile = object(&rules, "t:pile", AT);
    pile.guards = Some(h3_adventure::Guards {
        army: army(&[(IMP, 1)]),
        question: false,
    });
    let mut fought = game(&rules, vec![pile], |_| {});
    play(&mut fought, &rules, walk(&[AT]));
    let mut memory = turn_memory(&fought);
    assert_eq!(
        crate::computer::turn::shop(&fought, &rules, RED, &mut memory, SearchFog::Computer),
        None
    );
}

// covers: CPU-ANS-009
#[test]
fn an_arrangement_has_one_encoding_and_is_given_once() {
    let mut out = Vec::new();
    let arrange = Arrange::new(HeroId::new(3), true);
    arrange.encode(&mut out);
    assert_eq!(out, [3, 0, 0]);
    assert_eq!(Arrange::decode(&mut Reader(&out)), Some(arrange));
    for end in 0..out.len() {
        assert_eq!(Arrange::decode(&mut Reader(&out[..end])), None, "{end}");
    }
    let mut done = Vec::new();
    Arrange::new(HeroId::new(3), false).encode(&mut done);
    assert_eq!(done, [3, 0, 1]);
}
